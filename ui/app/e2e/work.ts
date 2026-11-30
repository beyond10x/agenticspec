// The work ratchet of the local browser steps (check:site, check:app, check:studio, check:views).
// scripts/work-count.sh runs a step's Playwright command under `perf stat`, which counts the
// instructions retired in user space by every process of the step (the runner, its server, the
// browsers), and e2e/network.ts records what the pages the tests open load. This file writes both
// into work.json beside the count and holds them against the step's baseline: worse beyond the
// tolerance fails, and so does better, until the improvement is taken into the baseline with
// WORK_RATCHET=write in the same change. Held by e2e/work.test.ts under vitest.
//
// The network is held per type of resource (document, script, stylesheet, ...): the resources the
// step's pages load, each counted once, and their bytes. The requests and bytes per page are
// written into work.json for reading, not held: on the docs site which page a lazy frame or a
// route's code is loaded under depends on how fast the test moves on.
//
// Usage: node e2e/work.ts <step> <baseline.json> <dir>; <dir> holds perf.csv and net-*.json.

import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, relative } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { note, type Resources, type Tally } from './network.ts';

export interface Entry {
  value: number;
  tolerance: number;
  decision?: string;
}

export interface TypeEntry {
  requests: Entry;
  bytes: Entry;
}

/** The `work` key of a step's baseline file. */
export interface Work {
  about: string;
  tolerances: Record<string, string>;
  instructions?: Entry;
  network: Record<string, TypeEntry>;
}

export interface Measured {
  /** Null where the host has no counter of retired instructions. */
  instructions: number | null;
  /** Per type of resource: the resources loaded, each once, and their bytes. */
  network: Tally;
  /** Per page: every request it sent and the bytes of the responses. Written, not held. */
  pages: Tally;
}

export const ABOUT =
  'Lower is better. Written by WORK_RATCHET=write from target/work/<step> (scripts/work-count.sh, ui/app/e2e/work.ts): the instructions retired in user space by every process of the step, and per type the resources its pages load, each counted once, and their bytes.';

export const TOLERANCES = {
  instructions: '5 % of the value',
  requests: 'exact (0)',
  bytes: '0.5 % of the value, at least 1024',
};

export function tolerance(kind: 'instructions' | 'requests' | 'bytes', value: number): number {
  if (kind === 'instructions') return Math.round(value * 0.05);
  if (kind === 'bytes') return Math.max(1024, Math.round(value * 0.005));
  return 0;
}

/** The count of `perf stat -x,` output: the first field of its first line that is not a comment. */
export function parsePerf(csv: string): number | null {
  const line = csv.split('\n').find((l) => l.trim() && !l.startsWith('#'));
  if (!line) return null;
  const n = Number(line.split(',')[0]);
  return Number.isFinite(n) && n > 0 ? n : null;
}

const sorted = <T>(o: Record<string, T>): Record<string, T> =>
  Object.fromEntries(Object.entries(o).sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0)));

/** The tallies of all workers, summed per page. */
export function merge(tallies: Tally[]): Tally {
  const out: Tally = {};
  for (const t of tallies) {
    for (const [page, v] of Object.entries(t)) {
      const o = (out[page] ??= { requests: 0, bytes: 0 });
      o.requests += v.requests;
      o.bytes += v.bytes;
    }
  }
  return sorted(out);
}

/** The resources of all workers, each counted once (`note` of e2e/network.ts), per type. */
export function byType(all: Resources[]): Tally {
  const seen: Resources = {};
  for (const r of all) for (const [key, v] of Object.entries(r)) note(seen, key, v.type, v.bytes);
  const out: Tally = {};
  for (const v of Object.values(seen)) {
    const o = (out[v.type] ??= { requests: 0, bytes: 0 });
    o.requests += 1;
    o.bytes += v.bytes;
  }
  return sorted(out);
}

function check(label: string, v: number, e: Entry, problems: string[]) {
  if (v > e.value + e.tolerance) problems.push(`${label}: ${v}, worse than ${e.value} (tolerance ${e.tolerance})`);
  else if (v < e.value - e.tolerance) problems.push(`${label}: ${v}, better than ${e.value}: take it with WORK_RATCHET=write`);
}

/** What fails the step: each value against its baseline entry, both ways. */
export function compare(base: Work | undefined, now: Measured): string[] {
  if (!base) return ['no baseline: take it with WORK_RATCHET=write'];
  const problems: string[] = [];
  if (now.instructions !== null) {
    if (!base.instructions) problems.push('instructions: not in the baseline');
    else check('instructions', now.instructions, base.instructions, problems);
  }
  for (const [type, v] of Object.entries(now.network)) {
    const b = base.network[type];
    if (!b) {
      problems.push(`${type}: not in the baseline`);
      continue;
    }
    check(`${type} requests`, v.requests, b.requests, problems);
    check(`${type} bytes`, v.bytes, b.bytes, problems);
  }
  for (const type of Object.keys(base.network)) if (!(type in now.network)) problems.push(`${type}: in the baseline, not measured`);
  return problems;
}

function entry(kind: 'instructions' | 'requests' | 'bytes', v: number, old: Entry | undefined): Entry {
  if (old && Math.abs(v - old.value) <= old.tolerance) return old;
  return { value: v, tolerance: tolerance(kind, v), ...(old?.decision ? { decision: old.decision } : {}) };
}

/** The baseline that takes this run: a value within its old tolerance keeps the old entry. */
export function write(base: Work | undefined, now: Measured): Work {
  const instructions = now.instructions !== null ? entry('instructions', now.instructions, base?.instructions) : base?.instructions;
  const out: Work = {
    about: base?.about?.startsWith(ABOUT) ? base.about : ABOUT,
    tolerances: TOLERANCES,
    ...(instructions ? { instructions } : {}),
    network: {},
  };
  for (const [type, v] of Object.entries(now.network)) {
    const b = base?.network[type];
    out.network[type] = { requests: entry('requests', v.requests, b?.requests), bytes: entry('bytes', v.bytes, b?.bytes) };
  }
  return out;
}

/** A value of the baseline made worse than on main needs a decision id beside it. */
export function againstMain(main: Work | undefined, cur: Work): string[] {
  if (!main) return [];
  const problems: string[] = [];
  const worse = (label: string, m: Entry | undefined, c: Entry | undefined) => {
    if (m && c && c.value > m.value + m.tolerance && !c.decision) problems.push(`${label}: ${m.value} to ${c.value} without a decision id`);
  };
  worse('instructions', main.instructions, cur.instructions);
  for (const [type, m] of Object.entries(main.network)) {
    const c = cur.network[type];
    worse(`${type} requests`, m.requests, c?.requests);
    worse(`${type} bytes`, m.bytes, c?.bytes);
  }
  return problems;
}

function onMain(file: string): Work | undefined {
  const root = fileURLToPath(new URL('../../../', import.meta.url));
  for (const ref of ['origin/main', 'main']) {
    try {
      const doc = JSON.parse(execFileSync('git', ['show', `${ref}:${relative(root, file)}`], { cwd: root, stdio: ['ignore', 'pipe', 'ignore'] }).toString());
      return doc.work;
    } catch {
      // not on this ref
    }
  }
  return undefined;
}

function main(argv: string[]): number {
  const [step, file, dir] = argv;
  if (!step || !file || !dir) {
    console.error('usage: node e2e/work.ts <step> <baseline.json> <dir>');
    return 2;
  }
  const perf = `${dir}/perf.csv`;
  const nets = (existsSync(dir) ? readdirSync(dir).filter((f) => /^net-.*\.json$/.test(f)) : []).map(
    (f) => JSON.parse(readFileSync(`${dir}/${f}`, 'utf8')) as { pages: Tally; resources: Resources },
  );
  const now: Measured = {
    instructions: existsSync(perf) ? parsePerf(readFileSync(perf, 'utf8')) : null,
    network: byType(nets.map((n) => n.resources)),
    pages: merge(nets.map((n) => n.pages)),
  };
  writeFileSync(`${dir}/work.json`, `${JSON.stringify(now, null, 2)}\n`);
  const sum = (t: Tally) => Object.values(t).reduce((a, p) => ({ requests: a.requests + p.requests, bytes: a.bytes + p.bytes }), { requests: 0, bytes: 0 });
  const loaded = sum(now.network);
  const sent = sum(now.pages);
  console.log(
    `work: ${step}: ${now.instructions === null ? 'instructions not counted (this host has no counter of retired instructions)' : `${now.instructions} instructions`}; ` +
      `${loaded.requests} resources of ${loaded.bytes} bytes; ${sent.requests} requests on ${Object.keys(now.pages).length} pages`,
  );
  const doc = existsSync(file) ? JSON.parse(readFileSync(file, 'utf8')) : {};
  if (process.env.WORK_RATCHET === 'write') {
    doc.work = write(doc.work, now);
    mkdirSync(dirname(file), { recursive: true });
    writeFileSync(file, `${JSON.stringify(doc, null, 2)}\n`);
    console.log(`work: ${step}: written into ${file}`);
  }
  const problems = [...compare(doc.work, now), ...againstMain(onMain(file), doc.work ?? { about: '', tolerances: {}, network: {} })];
  for (const p of problems) console.error(`work: ${step}: ${p}`);
  return problems.length ? 1 : 0;
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) process.exit(main(process.argv.slice(2)));

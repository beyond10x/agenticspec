// The pure parts of the round tools (e2e/measure.spec.ts, e2e/report.spec.ts, ux/round.sh), held
// by e2e/round-lib.test.ts under vitest.

/** Where a round's raw run files go, under target/ux/: one directory per round and phase. */
export function measureDir(round: string, phase: string): string {
  return `measure/${round}${phase ? `-${phase}` : ''}/`;
}

/** The file stem of a run: a B run carries "+B" after the scenario. */
export function runId(name: string, variant: 'A' | 'B', vp: { width: number; height: number }, theme: string): string {
  return `${name}${variant === 'B' ? '+B' : ''}-${vp.width}x${vp.height}-${theme}`;
}

export interface Entry {
  value: number;
  tolerance: number;
  decision?: string;
}

const num = (x: number) => String(Math.round(x * 10_000) / 10_000);

/** A metric cell of the report: the value, its baseline with the difference and the verdict, and the last round's value when it differs. */
export function cell(value: number, base: Entry | undefined, last: number | undefined, lastId: string): string {
  let out = num(value);
  if (!base) out += ' (no base)';
  else if (value === base.value) out += ` (base ${num(base.value)})`;
  else {
    const d = value - base.value;
    const verdict = d > base.tolerance ? `beyond ${num(base.tolerance)}` : d < -base.tolerance ? 'better: take it' : `within ${num(base.tolerance)}`;
    out += ` (base ${num(base.value)}, ${d > 0 ? '+' : ''}${num(d)} ${verdict})`;
  }
  if (last !== undefined && last !== value) out += ` (${lastId} ${num(last)})`;
  return out;
}

/** The key of a problem: an axe rule without its nodes, a layout problem without its positions. */
export function problemKey(p: string): string {
  const axe = /^(axe \S+ \S+?):/.exec(p);
  if (axe) return axe[1];
  return p.replace(/\s*\([^()]*\d[^()]*\)\s*$/, '');
}

/** The nodes an axe problem names, 1 for any other problem. */
export function problemNodes(p: string): number {
  const m = /: (\d+) node\(s\)/.exec(p);
  return m ? Number(m[1]) : 1;
}

/** The scroll actions of a bot log. */
export function scrolls(log: string[]): number {
  return log.filter((l) => l.startsWith('scroll ')).length;
}

/** The shot a worst moment shows: the full page when the moment took one. */
export function worstShot(m: { shot: string; full?: string }): string {
  return m.full ?? m.shot;
}

export interface FindingHead {
  id: string;
  severity: string;
  status: string;
  filed_in: string;
  closed_in: string;
}

/** The findings open at the end of `round`: filed in it or before, and not closed in it or before. */
export function openAt(fs: FindingHead[], round: string): { S1: number; S2: number; S3: number } {
  const out = { S1: 0, S2: 0, S3: 0 };
  for (const f of fs) {
    if (!f.filed_in || f.filed_in > round) continue;
    if (f.status === 'closed' && f.closed_in && f.closed_in <= round) continue;
    if (f.severity === 'S1' || f.severity === 'S2' || f.severity === 'S3') out[f.severity] += 1;
  }
  return out;
}

/**
 * The scenarios the trend sums: every scenario of the adapter but the rotating cards (T21 of R-04).
 * A rotating card is measured and gated like the rest; it stays out of the trend and the ratchet, so a row compares
 * with the row before it as long as the summed set is the same, and the row names its count.
 */
export function summed(scenarios: string[], rotating: string[] = []): string[] {
  return scenarios.filter((s) => !rotating.includes(s));
}

export const TREND_HEAD =
  '# Trend\n\nOne row per round (ux/round.sh), from the round\'s last measure. Pass: a run that both completes (the target in view and right) and is clean (no layout or axe problem at any moment); the report counts the two apart. The pass counts, the distinct problems and the sums cover the summed scenarios only: every scenario of the adapter but its rotating cards. Open S1/S2/S3: the findings open at the end of the round, recomputed from the records (`filed_in`, `closed_in`) whenever a row is written.\n\n| round | date | summed scenarios | gating pass | measured pass | distinct problems | actions (sum) | looks (sum) | reading load max (sum) | open S1/S2/S3 |\n|---|---|---|---|---|---|---|---|---|---|\n';

/** A row of trend.md; the open counts are written later from the records. */
export function trendRow(r: {
  round: string;
  date: string;
  scenarios: number;
  gating: [number, number];
  measured: [number, number];
  problems: number;
  actions: number;
  looks: number;
  reading: number;
}): string {
  return `| ${r.round} | ${r.date} | ${r.scenarios} | ${r.gating[0]}/${r.gating[1]} | ${r.measured[0]}/${r.measured[1]} | ${r.problems} | ${r.actions} | ${r.looks} | ${r.reading} | x |`;
}

export interface RunSummary {
  id: string;
  complete: boolean;
  clean: boolean;
  scrolls: number;
  problems: number;
}

export interface RoundSummary {
  runs: RunSummary[];
  metrics: Record<string, Record<string, number>>;
}

const yesNo = (b: boolean) => (b ? 'yes' : 'no');

/** What changed from the last round to this one: runs (completion, cleanliness, scrolls, problems), then metric cells. */
export function moved(last: RoundSummary, now: RoundSummary): string[] {
  const out: string[] = [];
  const before = new Map(last.runs.map((r) => [r.id, r]));
  const ids = new Set(now.runs.map((r) => r.id));
  for (const r of [...now.runs].sort((a, b) => a.id.localeCompare(b.id))) {
    const b = before.get(r.id);
    if (!b) {
      out.push(`run ${r.id}: new`);
      continue;
    }
    const d: string[] = [];
    if (b.complete !== r.complete) d.push(`complete ${yesNo(b.complete)} to ${yesNo(r.complete)}`);
    if (b.clean !== r.clean) d.push(`clean ${yesNo(b.clean)} to ${yesNo(r.clean)}`);
    if (b.scrolls !== r.scrolls) d.push(`scrolls ${b.scrolls} to ${r.scrolls}`);
    if (b.problems !== r.problems) d.push(`problems ${b.problems} to ${r.problems}`);
    if (d.length) out.push(`run ${r.id}: ${d.join(', ')}`);
  }
  for (const id of [...before.keys()].sort()) if (!ids.has(id)) out.push(`run ${id}: gone`);
  for (const id of Object.keys(now.metrics).sort()) {
    for (const [k, v] of Object.entries(now.metrics[id])) {
      const l = last.metrics[id]?.[k];
      if (l !== undefined && l !== v) out.push(`metric ${id} ${k}: ${num(l)} to ${num(v)}`);
    }
  }
  return out;
}

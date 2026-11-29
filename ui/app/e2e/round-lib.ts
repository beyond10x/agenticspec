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

/**
 * A metric cell of the report: the value, its baseline with the difference and the verdict, and the
 * last round's value when it differs. Without a baseline a rotating card says it is not ratcheted,
 * and a fixed card that the ratchet fails on says so (T34 of R-06).
 */
export function cell(value: number, base: Entry | undefined, last: number | undefined, lastId: string, rotating = false): string {
  let out = num(value);
  if (!base) out += rotating ? ' (rotating card, not ratcheted)' : ' (no base: the ratchet fails until it is written)';
  else if (value === base.value) out += ` (base ${num(base.value)})`;
  else {
    const d = value - base.value;
    const verdict = d > base.tolerance ? `beyond ${num(base.tolerance)}` : d < -base.tolerance ? 'better: take it' : `within ${num(base.tolerance)}`;
    out += ` (base ${num(base.value)}, ${d > 0 ? '+' : ''}${num(d)} ${verdict})`;
  }
  if (last !== undefined && last !== value) out += ` (${lastId} ${num(last)})`;
  return out;
}

/**
 * The uncommitted files of a measure, split (T39 of R-07): the app is what the bundle is built from
 * (ui/app/src without its unit tests and its test fixtures module), the fixtures are the data the
 * app shows, and the rest are the round's tools, cards and adapter.
 */
export function splitChanged(paths: string[]): { app: string[]; fixtures: string[]; tools: string[] } {
  const isApp = (p: string) => p.startsWith('ui/app/src/') && !/\.test\.ts$/.test(p) && !p.startsWith('ui/app/src/testing/');
  return {
    app: paths.filter(isApp),
    fixtures: paths.filter((p) => p.startsWith('ui/fixtures/')),
    tools: paths.filter((p) => !isApp(p) && !p.startsWith('ui/fixtures/')),
  };
}

/**
 * How far the cards' expectations are checked (T36 of R-06, T40 of R-07): an entry of `CHECKS` that
 * says "in part" is not counted as checked, one that starts "none" is checked by nothing.
 */
export function coverage(checks: string[]): { full: number; part: number; none: number } {
  const none = checks.filter((c) => c.startsWith('none')).length;
  const part = checks.filter((c) => !c.startsWith('none') && /\bin part\b/.test(c)).length;
  return { full: checks.length - none - part, part, none };
}

export interface DecisionRun {
  scenario: string;
  viewport: string;
  gating: boolean;
  metrics: Record<string, number>;
}

/**
 * The rows of a decision table (SKILL.md § 3.4 step 3): every key on which B differs from A, at every
 * viewport, the measured-only ones too, each marked (the table left them out from R-04 to R-06).
 * `tolerance` answers for a scenario@viewport and a key; a viewport without a baseline entry has 0.
 */
export function decisionRows(a: DecisionRun[], b: DecisionRun[], keys: string[], tolerance: (id: string, key: string) => number): string[] {
  const rows: string[] = [];
  for (const rb of [...b].sort((x, y) => Number(y.gating) - Number(x.gating))) {
    const ra = a.find((r) => r.scenario === rb.scenario && r.viewport === rb.viewport);
    if (!ra) continue;
    const id = `${rb.scenario}@${rb.viewport}`;
    for (const k of keys) {
      if (ra.metrics[k] === rb.metrics[k]) continue;
      const diff = rb.metrics[k] - ra.metrics[k];
      const tol = tolerance(id, k);
      const verdict = diff > tol ? 'worse beyond tolerance' : diff < -tol ? 'better beyond tolerance' : 'within tolerance';
      rows.push(`| ${id} | ${rb.gating ? 'gating' : 'measured only'} | ${k} | ${ra.metrics[k]} | ${rb.metrics[k]} | ${verdict} |`);
    }
  }
  return rows;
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

/** The header fields of a finding record (SKILL.md § 5), with filed_in and closed_in of this repository. */
export const FINDING_FIELDS = ['id', 'title', 'class', 'severity', 'metric', 'status', 'found_by', 'found_on', 'evidence_recording', 'evidence_screenshot', 'evidence_lines', 'regression_asset', 'filed_in', 'closed_in'];

/** The paths a record's evidence names: a directory and a file with an extension. */
const EVIDENCE_PATH = /\b(?:ux|ui|target|website|crates)\/[\w./@+-]*\.(?:json|jpe?g|png|md|ts|vue|log|txt)\b/g;

/**
 * What is wrong with one finding record (the findings rule, e2e/records.spec.ts): a missing field, an
 * id that is not its file's, filed_in and closed_in against its status, a found_on that is not A, B or
 * both (SKILL.md § 3.4 step 2 counts it), evidence that is not in the repository, and a closed S1 or S2
 * without a regression asset that exists. `exists` answers for a path from the repository root.
 */
export function recordProblems(file: string, text: string, exists: (path: string) => boolean): string[] {
  const problems: string[] = [];
  const fields: Record<string, string> = Object.fromEntries(
    text
      .split('\n\n')[0]
      .split('\n')
      .map((l) => /^([a-z_]+):\s*(.*)$/.exec(l))
      .filter((m): m is RegExpExecArray => !!m)
      .map((m) => [m[1], m[2].trim()]),
  );
  for (const k of FINDING_FIELDS) if (!(k in fields)) problems.push(`${file}: no ${k}`);
  if (fields.id !== file.replace(/\.md$/, '')) problems.push(`${file}: id ${fields.id}`);
  if (!/^R-\d{2}$/.test(fields.filed_in ?? '')) problems.push(`${file}: filed_in ${fields.filed_in} is not R-nn`);
  if (fields.status === 'closed' ? !/^R-\d{2}$/.test(fields.closed_in ?? '') : (fields.closed_in ?? '') !== '')
    problems.push(`${file}: status ${fields.status} with closed_in "${fields.closed_in}"`);
  if ('found_on' in fields && !['A', 'B', 'both'].includes(fields.found_on)) problems.push(`${file}: found_on "${fields.found_on}" is not A, B or both`);
  // Evidence a later round can overwrite or that was never kept cannot be recomputed (T18 of R-03).
  for (const k of ['evidence_recording', 'evidence_screenshot']) {
    for (const p of (fields[k] ?? '').match(EVIDENCE_PATH) ?? []) if (!exists(p)) problems.push(`${file}: ${k} names ${p}, which is not in the repository`);
  }
  if (fields.status === 'closed' && (fields.severity === 'S1' || fields.severity === 'S2')) {
    const asset = (fields.regression_asset ?? '').split(/[\s#]/)[0];
    if (!asset || asset === 'none') problems.push(`${file}: closed ${fields.severity} without a regression asset`);
    else if (!exists(asset)) problems.push(`${file}: regression asset ${asset} does not exist`);
  }
  return problems;
}

/**
 * The worst moments a report shows (T24 of R-04): heaviest first, gating before measured-only, at most
 * one per run group (scenario, version and viewport) and one per defect, so that one defect seen at
 * five viewports takes one slot and the next defect gets the second.
 */
export function pickWorst<T extends { group: string; defect: string; weight: number; gating: boolean }>(cands: T[], n: number): T[] {
  const groups = new Set<string>();
  const defects = new Set<string>();
  const out: T[] = [];
  for (const c of cands.filter((x) => x.weight > 0).sort((a, b) => b.weight - a.weight || Number(b.gating) - Number(a.gating))) {
    if (out.length >= n) break;
    if (groups.has(c.group) || defects.has(c.defect)) continue;
    groups.add(c.group);
    defects.add(c.defect);
    out.push(c);
  }
  return out;
}

/**
 * The metrics a UI measures (T6 of R-01): without a guidance cue there is no cue to steer back
 * (SKILL.md § 7, step 3), so `screen_only.steers` is not a measurement and stays out of the metrics,
 * the ratchet and the baseline.
 */
export function unmeasured(guidanceCue: unknown): string[] {
  return guidanceCue ? [] : ['screen_only.steers'];
}

/**
 * Metric keys a tool fix replaced, each with its successor: the comparison with the baseline on main
 * skips them, and the successor enters the baseline in the same change. T12 of R-02: the cumulative
 * layout shift, page load included, became the worst window of the run (e2e/bot.ts `cut`).
 */
export const RETIRED: Record<string, string> = { 'layout_shift.score': 'layout_shift.max_window' };

/** The metrics without the keys the UI does not measure. */
export function measuredOnly(metrics: object, guidanceCue: unknown): Record<string, number> {
  const drop = unmeasured(guidanceCue);
  return Object.fromEntries(Object.entries(metrics).filter(([k]) => !drop.includes(k)));
}

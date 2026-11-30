// The replay file of a simulated run (`replay.json`, `agenticspec-sim-replay/1`) as the tests read
// it, the values a page must show at a time, and the generator of the large fixture: the replay of
// a run of 94,473 events, drawn here over the parts and links of the small run (one counter change
// or crossing per event) so that the test step simulates no large run.

/** `[t, queue, busy, seq]`: a part's counts from `t` on; `seq` is the line of events.jsonl, 0 for none. */
export type Count = [number, number, number, number];
/** `[t, spend]`: a part's spend in USD from `t` on. */
export type Spend = [number, number];
/** `[from, to, start, end, subject, seq]`: an item carried over the link from `from` to `to`. */
export type Crossing = [string, string, number, number, string, number];

export interface Run {
  variant: number;
  label: string;
  seed_index: number;
  seed: number;
  events: boolean;
  parts: Record<string, { counts: Count[]; spend: Spend[] }>;
  crossings: Crossing[];
}

export interface Replay {
  format: string;
  architecture: string;
  horizon_seconds: number;
  runs: Run[];
}

export const LARGE_EVENTS = 94_473;

/** The last entry of `series` at or before `t`. */
function lastAt<T extends [number, ...unknown[]]>(series: T[], t: number): T | undefined {
  let found: T | undefined;
  for (const p of series) {
    if (p[0] > t) break;
    found = p;
  }
  return found;
}

/** A part's queue length, busy count and spend at `t`. */
export function countsAt(run: Run, part: string, t: number): { queue: number; busy: number; spend: number } {
  const s = run.parts[part];
  const c = lastAt(s.counts, t);
  const m = lastAt(s.spend, t);
  return { queue: c ? c[1] : 0, busy: c ? c[2] : 0, spend: m ? m[1] : 0 };
}

/** Whether a crossing of the link from `from` to `to` spans `t`. */
export function carrying(run: Run, from: string, to: string, t: number): boolean {
  return run.crossings.some((c) => c[0] === from && c[1] === to && c[2] <= t && t < c[3]);
}

/**
 * A replay of one run of `events` events over a day, on the parts and links of `small`: each event
 * is a counter change of a part or, every third one, a crossing of a link. Deterministic.
 */
export function large(small: Replay, events = LARGE_EVENTS): Replay {
  const parts = [...new Set(small.runs.flatMap((r) => Object.keys(r.parts)))].sort();
  const pairs = [...new Set(small.runs.flatMap((r) => r.crossings.map((c) => `${c[0]}\u0000${c[1]}`)))]
    .sort()
    .map((k) => k.split('\u0000') as [string, string]);
  const h = 86_400;
  let seed = 1;
  const next = () => {
    seed = (seed * 1_103_515_245 + 12_345) % 2 ** 31;
    return seed / 2 ** 31;
  };
  const series: Run['parts'] = {};
  const state: Record<string, { q: number; b: number; s: number }> = {};
  for (const p of parts) {
    series[p] = { counts: [], spend: [] };
    state[p] = { q: 0, b: 0, s: 0 };
  }
  const crossings: Crossing[] = [];
  for (let i = 0; i < events; i++) {
    const t = ((i + 1) * h) / (events + 1);
    const seq = i + 1;
    if (pairs.length && i % 3 === 2) {
      const [from, to] = pairs[Math.floor(next() * pairs.length)];
      crossings.push([from, to, t, Math.min(h, t + next() * 900), `task-${i}`, seq]);
      continue;
    }
    const p = parts[Math.floor(next() * parts.length)];
    const s = state[p];
    if (next() < 0.5) s.q += 1;
    else if (s.q > 0) {
      s.q -= 1;
      s.b += 1;
    } else if (s.b > 0) s.b -= 1;
    else s.q += 1;
    series[p].counts.push([t, s.q, s.b, seq]);
    if (i % 4 === 0) {
      s.s += 0.0125;
      series[p].spend.push([t, s.s]);
    }
  }
  return {
    format: small.format,
    architecture: small.architecture,
    horizon_seconds: h,
    runs: [{ variant: 0, label: 'best', seed_index: 0, seed: 0, events: true, parts: series, crossings }],
  };
}

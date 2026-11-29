// The ratchet against ux/baseline.json (all keys lower is better). Runs after
// the gates, which wrote target/ux/metrics. Fails on a value worse than the baseline beyond its
// tolerance, on an improvement not taken into the baseline, on a missing value, and on a baseline
// made worse than on main without a decision id. UX_RATCHET=write takes the metrics into the
// baseline (an improvement, or a new scenario).

import { execFileSync } from 'node:child_process';
import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test } from '@playwright/test';
import type { Metrics } from './bot.ts';
import { RETIRED, summed, unmeasured } from './round-lib.ts';
import { adapter, OUT, UX } from './scenarios.ts';

// A rotating card is gated but not ratcheted (T31 of R-05): it would enter the baseline in one round
// and count as dropped from it in the round that rotates it out. A card made fixed enters it.
const RATCHETED = summed(adapter.scenarios, adapter.rotating);

const ROOT = fileURLToPath(new URL('../../../', import.meta.url));
const BASELINE = `${UX}baseline.json`;

interface Entry {
  value: number;
  tolerance: number;
  decision?: string;
}
interface Baseline {
  about: string;
  tolerances: Record<string, string>;
  scenarios: Record<string, Record<string, Entry>>;
}

const TOLERANCES = {
  counts: 'exact (0), for actions, looks and glances',
  steps: '5 % of the value, for time to act in steps and reading load in words',
  layout_shift: '0.01',
};

function tolerance(key: string, value: number): number {
  if (key.startsWith('layout_shift')) return 0.01;
  if (key.startsWith('reading_load') || key.includes('time_to_act')) return Math.round(value * 0.05 * 100) / 100;
  return 0;
}

function measured(): Record<string, Metrics> {
  const out: Record<string, Metrics> = {};
  for (const name of RATCHETED) {
    for (const vp of adapter.gating_viewports) {
      const id = `${name}@${vp.width}x${vp.height}`;
      const f = `${OUT}metrics/${id}.json`;
      if (existsSync(f)) out[id] = JSON.parse(readFileSync(f, 'utf8')).metrics;
    }
  }
  return out;
}

function onMain(): Baseline | null {
  for (const ref of ['origin/main', 'main']) {
    try {
      return JSON.parse(execFileSync('git', ['show', `${ref}:ux/baseline.json`], { cwd: ROOT, stdio: ['ignore', 'pipe', 'ignore'] }).toString());
    } catch {
      // not on this ref
    }
  }
  return null;
}

test('the metrics hold the baseline', () => {
  const now = measured();
  const want = RATCHETED.length * adapter.gating_viewports.length;
  const base: Baseline = existsSync(BASELINE)
    ? JSON.parse(readFileSync(BASELINE, 'utf8'))
    : { about: '', tolerances: TOLERANCES, scenarios: {} };
  if (process.env.UX_RATCHET === 'write') {
    for (const [id, m] of Object.entries(now)) {
      const old = base.scenarios[id] ?? {};
      // A value within its tolerance keeps the baseline's entry (R-06): writing it would let the
      // baseline drift worse by a tolerance at each write.
      base.scenarios[id] = Object.fromEntries(
        Object.entries(m).map(([k, v]) => [
          k,
          old[k] && Math.abs(v - old[k].value) <= old[k].tolerance
            ? old[k]
            : { value: v, tolerance: tolerance(k, v), ...(old[k]?.decision ? { decision: old[k].decision } : {}) },
        ]),
      );
    }
    base.about = 'Lower is better. Written by UX_RATCHET=write from target/ux/metrics (ui/app/e2e/ratchet.spec.ts); one scenario per gating viewport, light theme.';
    base.tolerances = TOLERANCES;
    writeFileSync(BASELINE, `${JSON.stringify(base, null, 2)}\n`);
  }
  const problems: string[] = [];
  if (Object.keys(now).length !== want) problems.push(`metrics of ${Object.keys(now).length} of ${want} scenario runs`);
  for (const [id, m] of Object.entries(now)) {
    const b = base.scenarios[id];
    if (!b) {
      problems.push(`${id}: not in the baseline`);
      continue;
    }
    for (const [k, v] of Object.entries(m)) {
      const e = b[k];
      if (!e) problems.push(`${id} ${k}: no baseline value`);
      else if (v > e.value + e.tolerance) problems.push(`${id} ${k}: ${v}, worse than ${e.value} (tolerance ${e.tolerance})`);
      else if (v < e.value - e.tolerance) problems.push(`${id} ${k}: ${v}, better than ${e.value}: take it with UX_RATCHET=write`);
    }
    for (const k of Object.keys(b)) if (!(k in m)) problems.push(`${id} ${k}: missing value`);
  }
  expect(problems).toEqual([]);
});

test('the baseline is no worse than on main without a decision id', () => {
  const main = onMain();
  test.skip(!main || !existsSync(BASELINE), 'no baseline on main yet');
  const base: Baseline = JSON.parse(readFileSync(BASELINE, 'utf8'));
  const problems: string[] = [];
  for (const [id, keys] of Object.entries(main!.scenarios)) {
    for (const [k, e] of Object.entries(keys)) {
      // A key the UI does not measure leaves the baseline by rule (T6 of R-01), not by a worse value.
      if (unmeasured(adapter.guidance_cue).includes(k)) continue;
      // A key a tool fix replaced leaves it by rule too; its successor enters the baseline in that change.
      if (k in RETIRED && base.scenarios[id]?.[RETIRED[k]]) continue;
      const cur = base.scenarios[id]?.[k];
      if (!cur) problems.push(`${id} ${k}: dropped from the baseline`);
      else if (cur.value > e.value + e.tolerance && !cur.decision) problems.push(`${id} ${k}: ${e.value} to ${cur.value} without a decision id`);
    }
  }
  expect(problems).toEqual([]);
});

// @vitest-environment node
// Unit tests of the round tools (ux/round.sh, e2e/measure.spec.ts, e2e/report.spec.ts): each test
// names the tool defect of a round review (T-number) it holds.

import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { cell, measureDir, moved, openAt, problemKey, problemNodes, scrolls, summed, TREND_HEAD, trendRow, worstShot, type RunSummary } from './round-lib.ts';

const ROUND_SH = fileURLToPath(new URL('../../../ux/round.sh', import.meta.url));

describe('T18 a round keeps the raw files of the rounds before it', () => {
  it('measures each round and phase into a directory of its own', () => {
    expect(measureDir('R-04', '')).toBe('measure/R-04/');
    expect(measureDir('R-04', 'after')).toBe('measure/R-04-after/');
    expect(measureDir('R-04', '')).not.toBe(measureDir('R-03', ''));
  });

  it('ux/round.sh deletes only the directory of the round it measures', () => {
    const removals = readFileSync(ROUND_SH, 'utf8')
      .split('\n')
      .filter((l) => /\brm\b/.test(l) && !l.trimStart().startsWith('#'));
    expect(removals.length).toBeGreaterThan(0);
    for (const l of removals) expect(l).toMatch(/target\/ux\/measure\/"?\$\{?tag\}?/);
  });
});

describe('T17 a metric cell says whether it holds the baseline', () => {
  it('names the tolerance and the verdict', () => {
    expect(cell(142, { value: 139, tolerance: 6.95 }, 142, 'R-03')).toBe('142 (base 139, +3 within 6.95)');
    expect(cell(150, { value: 139, tolerance: 6.95 }, undefined, 'R-03')).toBe('150 (base 139, +11 beyond 6.95)');
    expect(cell(1, { value: 2, tolerance: 0 }, 2, 'R-03')).toBe('1 (base 2, -1 better: take it) (R-03 2)');
    expect(cell(2, { value: 2, tolerance: 0 }, 2, 'R-03')).toBe('2 (base 2)');
    expect(cell(2, undefined, undefined, 'R-03')).toBe('2 (no base)');
  });
});

describe('T2 one problem is one key, whatever node comes first', () => {
  it('drops the node count and the nodes of an axe problem', () => {
    const a = 'axe serious color-contrast: 2 node(s), .tile .line';
    const b = 'axe serious color-contrast: 5 node(s), td.what, td.cost';
    expect(problemKey(a)).toBe(problemKey(b));
    expect(problemKey(a)).toBe('axe serious color-contrast');
    expect(problemNodes(b)).toBe(5);
  });

  it('drops the positions of a layout problem but keeps the element', () => {
    expect(problemKey('runs past the viewport: td.what (300..420 of 390)')).toBe('runs past the viewport: td.what');
    expect(problemKey('scrolls sideways in its box: div.log (420 > 358)')).toBe('scrolls sideways in its box: div.log');
  });
});

describe('T13 the report shows the scrolls a run needed', () => {
  it('counts the scroll actions of the bot log', () => {
    expect(scrolls(['look the target: 2', 'scroll 51.65625', 'look the target: 1'])).toBe(1);
    expect(scrolls(['look the target: 1'])).toBe(0);
  });
});

describe('T14 a worst moment shows the whole page', () => {
  it('takes the full-page shot of a moment with problems', () => {
    expect(worstShot({ shot: 'a-00.jpg', full: 'a-00-full.jpg' })).toBe('a-00-full.jpg');
    expect(worstShot({ shot: 'a-00.jpg' })).toBe('a-00.jpg');
  });
});

describe('T9 the open findings of a round are counted at its end, from the records', () => {
  const fs = [
    { id: 'UXF-001', severity: 'S1', status: 'closed', filed_in: 'R-01', closed_in: 'R-01' },
    { id: 'UXF-002', severity: 'S2', status: 'closed', filed_in: 'R-01', closed_in: 'R-02' },
    { id: 'UXF-003', severity: 'S3', status: 'open', filed_in: 'R-02', closed_in: '' },
  ];
  it('counts a finding from the round it was filed in to the round before it closed', () => {
    expect(openAt(fs, 'R-01')).toEqual({ S1: 0, S2: 1, S3: 0 });
    expect(openAt(fs, 'R-02')).toEqual({ S1: 0, S2: 0, S3: 1 });
    expect(openAt(fs, 'R-09')).toEqual({ S1: 0, S2: 0, S3: 1 });
  });
});

describe('T16 the report says what moved since the last round', () => {
  const run = (over: Partial<RunSummary>): RunSummary => ({
    id: 'failing-check 1280x720 light',
    complete: true,
    clean: true,
    scrolls: 1,
    problems: 0,
    ...over,
  });
  it('lists every run and metric cell that changed, and nothing else', () => {
    const lines = moved(
      { runs: [run({}), run({ id: 'agent-lane 390x844 light', complete: false })], metrics: { 'failing-check@1280x720': { 'screen_only.actions': 2, 'glance_cost.p95': 2 } } },
      { runs: [run({ scrolls: 0 }), run({ id: 'agent-lane 390x844 light' })], metrics: { 'failing-check@1280x720': { 'screen_only.actions': 1, 'glance_cost.p95': 2 } } },
    );
    expect(lines).toEqual([
      'run agent-lane 390x844 light: complete no to yes',
      'run failing-check 1280x720 light: scrolls 1 to 0',
      'metric failing-check@1280x720 screen_only.actions: 2 to 1',
    ]);
  });
  it('names a run that is new or gone', () => {
    expect(moved({ runs: [], metrics: {} }, { runs: [run({ id: 'back-to-list 1440x900 light' })], metrics: {} })).toEqual([
      'run back-to-list 1440x900 light: new',
    ]);
  });
});

describe('T21 and T4 the trend sums one set of scenarios and says what a pass is', () => {
  it('leaves the rotating cards out of the sums', () => {
    expect(summed(['a', 'b', 'c'], ['c'])).toEqual(['a', 'b']);
    expect(summed(['a', 'b'])).toEqual(['a', 'b']);
  });
  it('writes the count of summed scenarios into the row', () => {
    expect(trendRow({ round: 'R-05', date: '2026-11-29', scenarios: 6, gating: [28, 28], measured: [41, 42], problems: 1, actions: 21, looks: 29, reading: 1970 })).toBe(
      '| R-05 | 2026-11-29 | 6 | 28/28 | 41/42 | 1 | 21 | 29 | 1970 | x |',
    );
  });
  it('trend.md has the head the report writes: a pass is complete and clean, the sums name their scenarios', () => {
    const trend = readFileSync(fileURLToPath(new URL('../../../ux/rounds/trend.md', import.meta.url)), 'utf8');
    expect(trend.startsWith(TREND_HEAD)).toBe(true);
    for (const row of trend.split('\n').filter((l) => l.startsWith('| R-'))) expect(row.split('|').length).toBe(TREND_HEAD.split('\n').at(-3)!.split('|').length);
  });
});

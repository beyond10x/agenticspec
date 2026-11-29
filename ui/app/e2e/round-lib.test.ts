// @vitest-environment node
// Unit tests of the round tools (ux/round.sh, e2e/measure.spec.ts, e2e/report.spec.ts): each test
// names the tool defect of a round review (T-number) it holds.

import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { cell, coverage, decisionRows, measureDir, moved, openAt, measuredOnly, splitChanged, pickWorst, problemKey, problemNodes, recordProblems, scrolls, summed, TREND_HEAD, trendRow, worstShot, type RunSummary } from './round-lib.ts';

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
    expect(cell(2, undefined, undefined, 'R-03')).toBe('2 (no base: the ratchet fails until it is written)');
    expect(cell(2, undefined, undefined, 'R-03', true)).toBe('2 (rotating card, not ratcheted)');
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

describe('the findings rule checks found_on (R-05: the rule did not)', () => {
  const record = (foundOn: string) =>
    ['id: UXF-099', 'title: t', 'class: copy', 'severity: S3', 'metric: none', 'status: open', 'found_by: L7', `found_on: ${foundOn}`, 'evidence_recording: none', 'evidence_screenshot: none', 'evidence_lines: none', 'regression_asset: none', 'filed_in: R-06', 'closed_in:', '', 'Body.'].join('\n');
  it('takes A, B and both', () => {
    for (const v of ['A', 'B', 'both']) expect(recordProblems('UXF-099.md', record(v), () => true)).toEqual([]);
  });
  it('names any other value', () => {
    expect(recordProblems('UXF-099.md', record('A and B'), () => true)).toEqual(['UXF-099.md: found_on "A and B" is not A, B or both']);
    expect(recordProblems('UXF-099.md', record(''), () => true)).toEqual(['UXF-099.md: found_on "" is not A, B or both']);
  });
  it('still names evidence that is not in the repository', () => {
    const text = record('A').replace('evidence_screenshot: none', 'evidence_screenshot: target/ux/measure/R-06/shots/x.jpg');
    expect(recordProblems('UXF-099.md', text, (p) => !p.startsWith('target/'))).toEqual(['UXF-099.md: evidence_screenshot names target/ux/measure/R-06/shots/x.jpg, which is not in the repository']);
  });
});

describe('T24 the worst moments show different defects', () => {
  it('gives one defect seen at five viewports one slot', () => {
    const c = (group: string, defect: string, weight: number, gating = true) => ({ group, defect, weight, gating });
    const picked = pickWorst([c('a 1440', 'x', 11), c('a 1280', 'x', 11), c('a 1024', 'x', 11, false), c('b 1440', 'y', 2), c('c 1440', 'z', 1), c('d 1440', '', 0)], 6);
    expect(picked.map((p) => p.group)).toEqual(['a 1440', 'b 1440', 'c 1440']);
  });
});

describe('T39 and T40 of R-07: what the report counts as changed and as checked', () => {
  it('counts only the bundle\'s sources as the app, and the fixtures apart', () => {
    expect(splitChanged(['ui/app/src/testing/fixtures.test.ts', 'ui/app/src/testing/fixtures.ts', 'ui/fixtures/sessions.json', 'ui/app/e2e/bot.ts', 'ui/app/src/components/EventLog.vue'])).toEqual({
      app: ['ui/app/src/components/EventLog.vue'],
      fixtures: ['ui/fixtures/sessions.json'],
      tools: ['ui/app/src/testing/fixtures.test.ts', 'ui/app/src/testing/fixtures.ts', 'ui/app/e2e/bot.ts'],
    });
  });

  it('counts a check in part apart from a full one and from none', () => {
    expect(coverage(['truth: x', 'truth, in part: y', 'none: z', 'completion: w'])).toEqual({ full: 2, part: 1, none: 1 });
  });
});

describe('the gate type-checks the e2e suite (R-06: a syntax error in e2e got past vue-tsc)', () => {
  it('runs tsc on e2e/tsconfig.json, which takes every file of e2e/', () => {
    const gate = readFileSync(fileURLToPath(new URL('../../../scripts/check-app.sh', import.meta.url)), 'utf8');
    expect(gate.split('\n').filter((l) => !l.startsWith('#'))).toContain('npx tsc --noEmit -p e2e/tsconfig.json');
    const config = JSON.parse(readFileSync(fileURLToPath(new URL('./tsconfig.json', import.meta.url)), 'utf8'));
    expect(config.include).toContain('./**/*.ts');
  });
});

describe('the decision table names the measured-only viewports (R-04 to R-06 report reviews)', () => {
  const run = (viewport: string, gating: boolean, actions: number) => ({ scenario: 'agent-lane', viewport, gating, metrics: { 'screen_only.actions': actions, 'screen_only.looks': 3 } });
  it('lists a key B changes at a measured-only viewport, marked, after the gating ones', () => {
    const a = [run('1280x720', true, 2), run('1024x768', false, 2), run('390x844', false, 2)];
    const b = [run('390x844', false, 3), run('1280x720', true, 3), run('1024x768', false, 2)];
    expect(decisionRows(a, b, ['screen_only.actions', 'screen_only.looks'], () => 0)).toEqual([
      '| agent-lane@1280x720 | gating | screen_only.actions | 2 | 3 | worse beyond tolerance |',
      '| agent-lane@390x844 | measured only | screen_only.actions | 2 | 3 | worse beyond tolerance |',
    ]);
  });
});

describe('T6 steers are not a measurement without a guidance cue', () => {
  const m = { 'screen_only.actions': 2, 'screen_only.steers': 0 };
  it('leaves steers out with no cue and keeps them with one', () => {
    expect(measuredOnly(m, null)).toEqual({ 'screen_only.actions': 2 });
    expect(measuredOnly(m, 'the Next cue')).toEqual(m);
  });
});

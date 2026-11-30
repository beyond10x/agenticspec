// @vitest-environment node
// Unit tests of the work ratchet of the local browser steps (scripts/work-count.sh, e2e/work.ts):
// the count perf writes, the network the workers record and the verdict against a baseline.

import { describe, expect, it } from 'vitest';
import { note, pathKey, type Resources } from './network.ts';
import { againstMain, byType, compare, merge, parsePerf, tolerance, write, type Measured, type Work } from './work.ts';

const base = (): Work => ({
  about: 'test',
  tolerances: {},
  instructions: { value: 1_000_000, tolerance: 50_000 },
  network: {
    script: { requests: { value: 10, tolerance: 0 }, bytes: { value: 100_000, tolerance: tolerance('bytes', 100_000) } },
  },
});
const now = (instructions: number | null, requests = 10, bytes = 100_000): Measured => ({
  instructions,
  network: { script: { requests, bytes } },
  pages: {},
});

describe('the count of perf stat', () => {
  it('reads the instructions of a CSV line and skips its comment lines', () => {
    const csv = '# started on Mon Nov 30 10:00:00 2026\n\n123456789,,instructions:u,40102030,100.00,,\n';
    expect(parsePerf(csv)).toBe(123_456_789);
  });

  it('is null when the host has no counter', () => {
    expect(parsePerf('<not supported>,,instructions:u,0,100.00,,\n')).toBeNull();
    expect(parsePerf('<not counted>,,instructions:u,0,0.00,,\n')).toBeNull();
    expect(parsePerf('')).toBeNull();
  });
});

describe('the network of the step', () => {
  it('sums the requests of every worker per page', () => {
    expect(
      merge([
        { '/a/': { requests: 3, bytes: 300 } },
        { '/a/': { requests: 2, bytes: 200 }, '/b/': { requests: 1, bytes: 10 } },
      ]),
    ).toEqual({ '/a/': { requests: 5, bytes: 500 }, '/b/': { requests: 1, bytes: 10 } });
  });

  it('counts each resource of every worker once, by its type, at the largest size seen', () => {
    expect(
      byType([
        { '/a.js': { type: 'script', bytes: 100 }, '/docs/x': { type: 'document', bytes: 5 } },
        { '/a.js': { type: 'script', bytes: 120 }, '/b.js': { type: 'script', bytes: 30 } },
      ]),
    ).toEqual({ document: { requests: 1, bytes: 5 }, script: { requests: 2, bytes: 150 } });
  });

  it('gives a resource loaded as two types the same type whichever load came first', () => {
    const asOther = { '/a.js': { type: 'other', bytes: 100 } };
    const asScript = { '/a.js': { type: 'script', bytes: 100 } };
    expect(byType([asOther, asScript])).toEqual({ script: { requests: 1, bytes: 100 } });
    expect(byType([asScript, asOther])).toEqual({ script: { requests: 1, bytes: 100 } });
    const asFetch = { '/a.js': { type: 'fetch', bytes: 100 } };
    expect(byType([asScript, asFetch])).toEqual(byType([asFetch, asScript]));
  });

  it('records a resource once per worker by the same rule', () => {
    const r: Resources = {};
    note(r, '/a.js', 'other', 100);
    note(r, '/a.js', 'script', 90);
    note(r, '/b.js', 'script', 10);
    note(r, '/b.js', 'other', 20);
    expect(r).toEqual({ '/a.js': { type: 'script', bytes: 100 }, '/b.js': { type: 'script', bytes: 20 } });
  });

  it('names a page or a resource by its path and query, never by the port of the server', () => {
    expect(pathKey('http://127.0.0.1:41234/agenticspec/docs/kpis?tables=rows#x')).toBe('/agenticspec/docs/kpis?tables=rows');
    expect(pathKey('http://127.0.0.1:5555/agenticspec/docs/kpis')).toBe('/agenticspec/docs/kpis');
    expect(pathKey('about:blank')).toBe('about:blank');
  });
});

describe('the ratchet of the work', () => {
  it('holds a run within the tolerance', () => {
    expect(compare(base(), now(1_040_000))).toEqual([]);
    expect(compare(base(), now(960_000))).toEqual([]);
  });

  it('fails a run that does more work than the baseline and its tolerance', () => {
    expect(compare(base(), now(1_060_000))).toEqual(['instructions: 1060000, worse than 1000000 (tolerance 50000)']);
  });

  it('fails one more script, the request tolerance is 0', () => {
    expect(compare(base(), now(1_000_000, 11))).toEqual(['script requests: 11, worse than 10 (tolerance 0)']);
  });

  it('fails scripts that grew by the bytes of a page of script', () => {
    expect(compare(base(), now(1_000_000, 10, 150_000))).toEqual([
      `script bytes: 150000, worse than 100000 (tolerance ${tolerance('bytes', 100_000)})`,
    ]);
  });

  it('fails an improvement that is not taken into the baseline', () => {
    expect(compare(base(), now(900_000))).toEqual(['instructions: 900000, better than 1000000: take it with WORK_RATCHET=write']);
  });

  it('fails a type of resource that is new or gone', () => {
    const run = now(1_000_000);
    run.network.font = { requests: 1, bytes: 1 };
    expect(compare(base(), run)).toEqual(['font: not in the baseline']);
    expect(compare(base(), { instructions: 1_000_000, network: {}, pages: {} })).toEqual(['script: in the baseline, not measured']);
  });

  it('skips the instructions where the host counts none, and still holds the network', () => {
    expect(compare(base(), now(null))).toEqual([]);
    expect(compare(base(), now(null, 12))).toEqual(['script requests: 12, worse than 10 (tolerance 0)']);
  });

  it('fails a run without a baseline', () => {
    expect(compare(undefined, now(1))).toEqual(['no baseline: take it with WORK_RATCHET=write']);
  });

  it('writes a new value and keeps one within its tolerance', () => {
    const kept = write(base(), now(1_030_000, 10, 100_001));
    expect(kept.instructions).toEqual({ value: 1_000_000, tolerance: 50_000 });
    expect(kept.network.script.bytes.value).toBe(100_000);
    const taken = write(base(), now(800_000, 9));
    expect(taken.instructions).toEqual({ value: 800_000, tolerance: 40_000 });
    expect(taken.network.script.requests).toEqual({ value: 9, tolerance: 0 });
    expect(compare(taken, now(800_000, 9))).toEqual([]);
  });

  it('keeps the instructions of the baseline when the host counts none', () => {
    expect(write(base(), now(null)).instructions).toEqual({ value: 1_000_000, tolerance: 50_000 });
  });

  it('keeps the decision id of a value it rewrites', () => {
    const b = base();
    b.instructions = { value: 1_000_000, tolerance: 50_000, decision: 'D1' };
    expect(write(b, now(1_200_000)).instructions).toEqual({ value: 1_200_000, tolerance: 60_000, decision: 'D1' });
  });
});

describe('the baseline against main', () => {
  it('fails a value made worse without a decision id', () => {
    const cur = write(base(), now(1_200_000, 12));
    expect(againstMain(base(), cur)).toEqual([
      'instructions: 1000000 to 1200000 without a decision id',
      'script requests: 10 to 12 without a decision id',
    ]);
  });

  it('accepts a worse value with a decision id, a better one, and no baseline on main', () => {
    const cur = write(base(), now(1_200_000));
    cur.instructions!.decision = 'D1';
    expect(againstMain(base(), cur)).toEqual([]);
    expect(againstMain(base(), write(base(), now(800_000, 9)))).toEqual([]);
    expect(againstMain(undefined, cur)).toEqual([]);
  });

  it('accepts a type dropped from the baseline: the step no longer loads it', () => {
    const cur = base();
    cur.network = {};
    expect(againstMain(base(), cur)).toEqual([]);
  });
});

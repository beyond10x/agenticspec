import { describe, expect, it } from 'vitest';
import { placeTicks, scale } from './timeline.ts';

const MIN = 60_000;

describe('compressed time scale', () => {
  it('keeps one stretch linear', () => {
    const s = scale(Array.from({ length: 11 }, (_, i) => i * MIN), 1000);
    expect(s.breaks).toHaveLength(0);
    expect(s.x(0)).toBe(0);
    expect(s.x(5 * MIN)).toBeCloseTo(500, 6);
    expect(s.x(10 * MIN)).toBeCloseTo(1000, 6);
  });

  it('folds an idle gap into a break of fixed width', () => {
    const t = [0, 4 * MIN, 8 * MIN, 8 * MIN + 600 * MIN, 8 * MIN + 604 * MIN];
    const s = scale(t, 1000, { breakPx: 40 });
    expect(s.stretches).toHaveLength(2);
    expect(s.breaks).toHaveLength(1);
    expect(s.breaks[0].w).toBe(40);
    // The 10-hour gap takes 40 px; the two active stretches share the rest by duration.
    const [a, b] = s.stretches;
    expect(a.w / b.w).toBeCloseTo((8 + 0) / 4, 0);
    expect(s.x(t[t.length - 1])).toBeCloseTo(1000, 6);
    expect(s.x(t[2])).toBeLessThan(s.x(t[3]));
  });

  it('never puts more breaks than fit, so the axis ends at the width', () => {
    const t: number[] = [];
    for (let i = 0; i < 200; i++) t.push(i * 30 * MIN, i * 30 * MIN + MIN);
    const s = scale(t, 600, { breakPx: 36, breakShare: 0.3 });
    expect(s.breaks.length).toBeLessThanOrEqual(5);
    expect(s.x(t[t.length - 1])).toBeCloseTo(600, 6);
    const ends = s.stretches.map((x) => x.x + x.w);
    expect(Math.max(...ends)).toBeLessThanOrEqual(600 + 1e-6);
  });

  it('is monotonic over the whole session', () => {
    const t = [0, MIN, 90 * MIN, 91 * MIN, 400 * MIN, 401 * MIN, 402 * MIN];
    const s = scale(t, 800);
    let prev = -1;
    for (let x = 0; x <= 402 * MIN; x += MIN) {
      const px = s.x(x);
      expect(px).toBeGreaterThanOrEqual(prev);
      prev = px;
    }
  });

  it('labels ticks without overlap', () => {
    const s = scale([0, 3 * 3600_000], 900, { tickPx: 72 });
    for (let i = 1; i < s.ticks.length; i++) expect(s.ticks[i].x - s.ticks[i - 1].x).toBeGreaterThanOrEqual(72 * 0.8);
  });
});

describe('placed tick labels (UXF-027)', () => {
  const w = (label: string) => label.length * 7;
  const tick = (x: number, label: string) => ({ t: x, x, label });
  const ink = (p: { x: number; label: string; end: boolean }) => (p.end ? [p.x - 3 - w(p.label), p.x - 3] : [p.x + 3, p.x + 3 + w(p.label)]);

  it('keeps the end-anchored last label and drops the one it would print over', () => {
    const placed = placeTicks([tick(0, '09:20:05'), tick(100, '09:20:10'), tick(160, '09:20:15'), tick(240, '09:20:20')], 260, w);
    expect(placed.map((p) => p.label)).toEqual(['09:20:05', '09:20:10', '09:20:20']);
    expect(placed[placed.length - 1].end).toBe(true);
    for (let i = 1; i < placed.length; i++) expect(ink(placed[i])[0]).toBeGreaterThanOrEqual(ink(placed[i - 1])[1]);
  });

  it('drops a middle label that would touch the one before it', () => {
    expect(placeTicks([tick(0, '10:00'), tick(30, '10:01'), tick(80, '10:02')], 400, w).map((p) => p.label)).toEqual(['10:00', '10:02']);
  });

  it('keeps labels that fit as they are', () => {
    const placed = placeTicks([tick(0, '10:00'), tick(100, '10:05'), tick(200, '10:10')], 400, w);
    expect(placed.map((p) => [p.label, p.end])).toEqual([['10:00', false], ['10:05', false], ['10:10', false]]);
  });
});

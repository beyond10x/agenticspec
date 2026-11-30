// Hard gates 1 to 5 of the ui-iteration-loop on every scenario, gating viewport and theme: the
// screen-only user plays the scenario (L3) and the layout contract and axe-core run at every state
// (L2). The light-theme runs write the scenario's metrics to target/ux/metrics for the ratchet. The B
// of an open design decision (ux/adapter.json `decision`) passes the same gates on its scenarios; its
// metrics are written beside A's as <scenario>+B@<viewport>.json and the ratchet does not read them.

import { mkdirSync, writeFileSync } from 'node:fs';
import { expect, test as base } from '@playwright/test';
import { counted } from './network.ts';
import { Bot, settle, shiftObserver, where } from './bot.ts';
import { open } from './harness.ts';
import { axe, contract } from './layout.ts';
import { measuredOnly } from './round-lib.ts';
import { adapter, card, OUT, SCENARIOS, startOf, variants, whyNot } from './scenarios.ts';

const test = counted(base);

for (const { name, variant } of variants()) {
  const label = variant === 'B' ? `${name} on B` : name;
  for (const vp of adapter.gating_viewports) {
    for (const theme of adapter.themes) {
      test(`${label} ${vp.width}x${vp.height} ${theme}`, async ({ page }) => {
        const c = card(name);
        await page.setViewportSize(vp);
        await page.emulateMedia({ reducedMotion: 'reduce' });
        await page.addInitScript(shiftObserver);
        const problems: string[] = [];
        const check = async (label: string) => {
          for (const p of await contract(page)) problems.push(`${label}: ${p}`);
          for (const p of await axe(page)) problems.push(`${label}: ${p}`);
        };
        await open(page, startOf(c, variant), theme);
        const bot = new Bot(page, check);
        await settle(page);
        await check('start');
        const s = SCENARIOS[name];
        await s.act(bot, c);
        const target = s.target(page, c);
        await bot.reach(target, 'the target').catch(() => {});
        const seen = await where(target);
        const right = await s.truth(page, c);
        // Gate 3: the end state is on the screen and is the right one.
        expect.soft(seen, 'completion_miss: the target is not fully in view').toBe(1);
        expect.soft(right, `false_complete: the target does not show the truth; ${right ? '' : await whyNot(target, c.truth)}`).toBe(true);
        // Gates 1, 2 and 5.
        expect.soft(problems, bot.log.join('\n')).toEqual([]);
        if (theme === adapter.metric_viewport_theme) {
          mkdirSync(`${OUT}metrics`, { recursive: true });
          writeFileSync(
            `${OUT}metrics/${name}${variant === 'B' ? '+B' : ''}@${vp.width}x${vp.height}.json`,
            `${JSON.stringify({ scenario: name, viewport: vp, metrics: measuredOnly(await bot.metrics(), adapter.guidance_cue), log: bot.log }, null, 2)}\n`,
          );
        }
      });
    }
  }
}

// The contract itself (T5 of R-01, T27 of R-05): it sees svg text that runs past its svg across and
// down, and not the leading of a line box whose glyphs stay inside, as the timeline's title at y 10.
test('the layout contract sees svg text past its svg, across and down, and not a line box', async ({ page }) => {
  await page.setViewportSize({ width: 600, height: 400 });
  const svg = (x: number, y: number) =>
    `<svg width="200" height="40" style="display:block;overflow:visible;margin:60px"><text x="${x}" y="${y}" font-size="12">10:20:20</text></svg>`;
  const past = async (kind: string) => (await contract(page)).filter((p) => p.startsWith(kind));
  for (const [x, y] of [[20, 20], [20, 10]]) {
    await page.setContent(svg(x, y));
    expect(await contract(page)).toEqual([]);
  }
  await page.setContent(svg(190, 20));
  expect(await past('svg text runs past its svg:')).toHaveLength(1);
  for (const y of [52, 5]) {
    await page.setContent(svg(20, y));
    expect(await past('svg text runs past its svg vertically:')).toHaveLength(1);
  }
});

// UXF-027 of R-05: two labels of one svg printed over each other are a problem; side by side, or one
// above the other, they are not.
test('the layout contract sees two svg texts printed over each other', async ({ page }) => {
  await page.setViewportSize({ width: 600, height: 400 });
  const two = (x2: number, y2: number) =>
    `<svg width="300" height="60" style="display:block;margin:20px"><text x="10" y="20" font-size="12">09:20:15</text><text x="${x2}" y="${y2}" font-size="12">09:20:20</text></svg>`;
  const over = async () => (await contract(page)).filter((p) => p.startsWith('svg texts print over each other:'));
  await page.setContent(two(40, 20));
  expect(await over()).toHaveLength(1);
  for (const [x, y] of [[120, 20], [10, 50], [10, 34]]) {
    await page.setContent(two(x, y));
    expect(await over()).toEqual([]);
  }
});

// T30 of R-05: a run that is not right says what its target showed and which truth it lacks.
test('a run that is not right names the truth its target lacks', async ({ page }) => {
  await page.setContent('<table><tbody><tr><td>Refuse</td><td>Classifier</td></tr></tbody></table>');
  const row = page.locator('tr').filter({ hasText: 'Refuse' });
  expect(await whyNot(row, { row: 'Refuse', agent: 'Sub-agent 1', by: 'Classifier' })).toBe('not right: the target reads "Refuse Classifier", without "Sub-agent 1"');
  expect(await whyNot(page.locator('li'), { row: 'Refuse' })).toBe('not right: the screen shows no target');
});

// Hard gates 1 to 5 of the ui-iteration-loop on every scenario, gating viewport and theme: the
// screen-only user plays the scenario (L3) and the layout contract and axe-core run at every state
// (L2). The light-theme runs write the scenario's metrics to target/ux/metrics for the ratchet. The B
// of an open design decision (ux/adapter.json `decision`) passes the same gates on its scenarios; its
// metrics are written beside A's as <scenario>+B@<viewport>.json and the ratchet does not read them.

import { mkdirSync, writeFileSync } from 'node:fs';
import { expect, test } from '@playwright/test';
import { Bot, settle, shiftObserver, where } from './bot.ts';
import { open } from './harness.ts';
import { axe, contract } from './layout.ts';
import { adapter, card, OUT, SCENARIOS, startOf, variants } from './scenarios.ts';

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
        expect.soft(right, 'false_complete: the target does not show the truth').toBe(true);
        // Gates 1, 2 and 5.
        expect.soft(problems, bot.log.join('\n')).toEqual([]);
        if (theme === adapter.metric_viewport_theme) {
          mkdirSync(`${OUT}metrics`, { recursive: true });
          writeFileSync(
            `${OUT}metrics/${name}${variant === 'B' ? '+B' : ''}@${vp.width}x${vp.height}.json`,
            `${JSON.stringify({ scenario: name, viewport: vp, metrics: await bot.metrics(), log: bot.log }, null, 2)}\n`,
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

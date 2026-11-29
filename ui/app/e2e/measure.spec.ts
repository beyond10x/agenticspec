// The Measure step of a round (not part of task check): every scenario at every gating and
// measured viewport in both themes, played by the screen-only user, with the layout contract and
// axe-core at every moment and a screenshot 0.75 s after it (and a full-page one at a moment with a
// problem). The B of an open design decision (ux/adapter.json `decision`) is played beside A on its
// scenarios. Writes target/ux/measure/<round>[-<phase>]/*.json and shots/ there, one directory per
// round and phase; e2e/report.spec.ts turns them into the round's report.

import { mkdirSync, writeFileSync } from 'node:fs';
import { test } from '@playwright/test';
import { Bot, settle, shiftObserver, where } from './bot.ts';
import { open } from './harness.ts';
import { axe, contract } from './layout.ts';
import { measureDir, measuredOnly, runId } from './round-lib.ts';
import { adapter, card, OUT, SCENARIOS, startOf, variants, whyNot, type Variant } from './scenarios.ts';

export interface Moment {
  label: string;
  shot: string;
  /** The full page at a moment with a problem, so the problem's element is in the frame. */
  full?: string;
  problems: string[];
}

export interface Run {
  scenario: string;
  variant: Variant;
  viewport: { width: number; height: number };
  theme: 'light' | 'dark';
  gating: boolean;
  moments: Moment[];
  metrics: Record<string, number>;
  completion: { seen: number; right: boolean; error: string | null };
  log: string[];
}

const MEASURE = `${OUT}${measureDir(process.env.UX_ROUND || 'local', process.env.UX_PHASE ?? '')}`;
const viewports = [
  ...adapter.gating_viewports.map((v) => ({ ...v, gating: true })),
  ...adapter.measured_viewports.map((v) => ({ ...v, gating: false })),
];


for (const { name, variant } of variants()) {
  for (const vp of viewports) {
    for (const theme of adapter.themes) {
      const id = runId(name, variant, vp, theme);
      test(id, async ({ page }) => {
        const c = card(name);
        mkdirSync(`${MEASURE}shots`, { recursive: true });
        await page.setViewportSize({ width: vp.width, height: vp.height });
        await page.emulateMedia({ reducedMotion: 'reduce' });
        await page.addInitScript(shiftObserver);
        const moments: Moment[] = [];
        const moment = async (label: string) => {
          const problems = [...(await contract(page)), ...(await axe(page))];
          await page.waitForTimeout(750);
          const stem = `${id}-${String(moments.length).padStart(2, '0')}`;
          await page.screenshot({ path: `${MEASURE}shots/${stem}.jpg`, type: 'jpeg', quality: 80 });
          let full: string | undefined;
          if (problems.length) {
            full = `${stem}-full.jpg`;
            await page.screenshot({ path: `${MEASURE}shots/${full}`, type: 'jpeg', quality: 70, fullPage: true });
          }
          moments.push({ label, shot: `${stem}.jpg`, ...(full ? { full } : {}), problems });
        };
        await open(page, startOf(c, variant), theme);
        const bot = new Bot(page, moment);
        await settle(page);
        await moment('start');
        const s = SCENARIOS[name];
        let error: string | null = null;
        try {
          await s.act(bot, c);
          await bot.reach(s.target(page, c), 'the target');
        } catch (e) {
          error = String(e instanceof Error ? e.message : e);
        }
        const target = s.target(page, c);
        const seen = await where(target);
        const right = await s.truth(page, c).catch(() => false);
        // A run that is not right says what its target showed instead (T30 of R-05).
        const completion = { seen, right, error: error ?? (right ? null : await whyNot(target, c.truth)) };
        await moment('completion');
        const run: Run = {
          scenario: name,
          variant,
          viewport: { width: vp.width, height: vp.height },
          theme,
          gating: vp.gating,
          moments,
          metrics: { ...measuredOnly(await bot.metrics(), adapter.guidance_cue) },
          completion,
          log: bot.log,
        };
        writeFileSync(`${MEASURE}${id}.json`, `${JSON.stringify(run, null, 2)}\n`);
      });
    }
  }
}

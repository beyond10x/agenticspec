// The scenarios of ux/adapter.json, played by the screen-only user. Each one starts on its page,
// does its task through visible controls and returns its target: the row or panel that shows the
// answer. `truth` says whether the target shows the scenario's truth (ux/scenarios/<name>).

import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import type { Locator, Page } from '@playwright/test';
import type { Bot } from './bot.ts';

export const UX = fileURLToPath(new URL('../../../ux/', import.meta.url));
export const OUT = fileURLToPath(new URL('../../../target/ux/', import.meta.url));

export interface Viewport {
  width: number;
  height: number;
}

export interface AlwaysVisible {
  id: string;
  role: 'banner' | 'searchbox' | 'group';
  name?: string;
  pages: string[];
}

export interface Adapter {
  scenarios: string[];
  gating_viewports: Viewport[];
  measured_viewports: Viewport[];
  themes: ('light' | 'dark')[];
  always_visible: AlwaysVisible[];
  metric_viewport_theme: 'light' | 'dark';
  axe_tags: string[];
  /** The open design decision (SKILL.md § 3.4): its B is built behind an address parameter and measured beside A. */
  decision?: Decision | null;
  /** The rotating cards of the round (SKILL.md § 3.1): measured and gated, left out of the trend's sums. */
  rotating?: string[];
  /** The element that tells the user what to do next, or null (SKILL.md § 1). */
  guidance_cue?: string | null;
}

export interface Decision {
  id: string;
  finding: string;
  b: string;
  param: string;
  scenarios: string[];
}

export type Variant = 'A' | 'B';

export const adapter: Adapter = JSON.parse(readFileSync(`${UX}adapter.json`, 'utf8'));

export interface Card {
  name: string;
  start: string;
  input: Record<string, string>;
  truth: Record<string, unknown>;
  expectations: string[];
}

export function card(name: string): Card {
  return JSON.parse(readFileSync(`${UX}scenarios/${name}/scenario.json`, 'utf8'));
}

/** The start address of a scenario in a version: B adds the decision's address parameter. */
export function startOf(c: Card, variant: Variant): string {
  if (variant === 'A' || !adapter.decision) return c.start;
  return `${c.start}${c.start.includes('?') ? '&' : '?'}${adapter.decision.param}`;
}

/** The runs of a viewport set: every scenario on A, and the decision's scenarios on B. */
export function variants(): { name: string; variant: Variant }[] {
  return [
    ...adapter.scenarios.map((name) => ({ name, variant: 'A' as const })),
    ...(adapter.decision?.scenarios ?? []).map((name) => ({ name, variant: 'B' as const })),
  ];
}

export interface Scenario {
  /** The task, done through visible controls. */
  act: (bot: Bot, c: Card) => Promise<void>;
  /** The row or panel that shows the answer. */
  target: (page: Page, c: Card) => Locator;
  /** Whether the screen shows the scenario's truth. */
  truth: (page: Page, c: Card) => Promise<boolean>;
}

const sessionRow = (page: Page, title: string) => page.getByRole('row').filter({ hasText: title });
const tileValue = (page: Page, label: string) =>
  page
    .locator('[data-ux-region="tiles"] .tile')
    .filter({ has: page.locator('.label', { hasText: new RegExp(`^${label}$`) }) })
    .locator('.value');

const rowsAre = async (page: Page, rows: string[]) =>
  JSON.stringify((await page.locator('tbody tr .title').allTextContents()).map((t) => t.trim())) === JSON.stringify(rows);

/** The overview's heading and tiles show the card's truth.heading and truth.tiles, where the card names them. */
async function figuresShow(page: Page, c: Card): Promise<boolean> {
  if (c.truth.heading !== undefined && !((await page.locator('h1 + .sub').textContent()) ?? '').includes(c.truth.heading as string)) return false;
  for (const [label, value] of Object.entries((c.truth.tiles ?? {}) as Record<string, string>)) {
    if ((await tileValue(page, label).textContent())?.trim() !== value) return false;
  }
  return true;
}

export const SCENARIOS: Record<string, Scenario> = {
  'find-session-by-search': {
    act: (bot, c) => bot.type(bot.page.getByRole('searchbox', { name: 'Search sessions' }), c.input.search, 'the search box'),
    target: (page, c) => sessionRow(page, (c.truth.rows as string[])[0]),
    async truth(page, c) {
      return (await rowsAre(page, c.truth.rows as string[])) && (await figuresShow(page, c));
    },
  },

  'back-to-list': {
    async act(bot, c) {
      await bot.type(bot.page.getByRole('searchbox', { name: 'Search sessions' }), c.input.search, 'the search box');
      await bot.click(sessionRow(bot.page, c.input.session), `the row of ${c.input.session}`);
      await bot.click(bot.page.getByRole('link', { name: c.input.back }), 'the way back to the list');
    },
    target: (page, c) => sessionRow(page, (c.truth.rows as string[])[0]),
    async truth(page, c) {
      if ((await page.getByRole('searchbox', { name: 'Search sessions' }).inputValue()) !== c.truth.search) return false;
      const slice = page.getByRole('group', { name: 'Time slice' }).getByRole('button', { name: c.truth.slice as string });
      if ((await slice.getAttribute('aria-pressed')) !== 'true') return false;
      return rowsAre(page, c.truth.rows as string[]);
    },
  },

  'slice-kpi-averages': {
    act: (bot, c) =>
      bot.click(bot.page.getByRole('group', { name: 'Time slice' }).getByRole('button', { name: c.input.slice }), `the ${c.input.slice} slice`),
    target: (page) => page.locator('[data-ux-region="tiles"]'),
    async truth(page, c) {
      const pressed = await page.getByRole('group', { name: 'Time slice' }).getByRole('button', { name: c.input.slice }).getAttribute('aria-pressed');
      if (pressed !== 'true') return false;
      // The figures of 24 h equal those of the default 72 h on the fixtures; the heading tells them apart.
      return figuresShow(page, c);
    },
  },

  'failing-check': {
    act: (bot, c) => bot.click(sessionRow(bot.page, c.input.session), `the row of ${c.input.session}`),
    target: (page, c) => page.locator('[data-ux-region="checks"] li').filter({ hasText: c.truth.check as string }),
    async truth(page, c) {
      const first = (await page.locator('[data-ux-region="checks"] li').first().textContent()) ?? '';
      return first.includes(c.truth.check as string) && first.includes(c.truth.status as string);
    },
  },

  'agent-lane': {
    async act(bot, c) {
      await bot.click(sessionRow(bot.page, c.input.session), `the row of ${c.input.session}`);
      await bot.click(bot.page.getByRole('button', { name: `Show only ${c.input.agent}` }), `the lane of ${c.input.agent}`);
    },
    target: (page, c) => page.getByRole('button', { name: `Show only ${c.input.agent}` }),
    async truth(page, c) {
      const lane = page.getByRole('button', { name: `Show only ${c.input.agent}` });
      if ((await lane.getAttribute('aria-pressed')) !== 'true') return false;
      const text = (await page.locator('[data-ux-region="timeline"]').textContent()) ?? '';
      return text.includes(c.truth.agent as string) && text.includes(c.truth.cost as string);
    },
  },

  'refused-call': {
    async act(bot, c) {
      await bot.click(sessionRow(bot.page, c.input.session), `the row of ${c.input.session}`);
      const events = bot.page.locator('[data-ux-region="events"]');
      await bot.click(events.getByRole('radio', { name: new RegExp(`^${c.input.filter}\\b`) }), `the ${c.input.filter} filter`);
    },
    target: (page, c) => page.locator('[data-ux-region="events"] tbody tr').filter({ hasText: c.truth.row as string }),
    async truth(page, c) {
      // What the row shows on the screen: a hidden cell does not count.
      const row = page.locator('[data-ux-region="events"] tbody tr').filter({ hasText: c.truth.row as string });
      if ((await row.count()) !== 1) return false;
      const text = await row.innerText();
      return text.includes(c.truth.agent as string) && text.includes(c.truth.by as string);
    },
  },

  'sub-agent-tools': {
    async act(bot, c) {
      await bot.click(sessionRow(bot.page, c.input.session), `the row of ${c.input.session}`);
      await bot.click(bot.page.getByRole('button', { name: `Show only ${c.input.agent}` }), `the lane of ${c.input.agent}`);
      const events = bot.page.locator('[data-ux-region="events"]');
      await bot.click(events.getByRole('radio', { name: new RegExp(`^${c.input.filter}\\b`) }), `the ${c.input.filter} filter`);
    },
    target: (page, c) => page.locator('[data-ux-region="events"] tbody tr').filter({ hasText: c.truth.row as string }),
    async truth(page, c) {
      const events = page.locator('[data-ux-region="events"]');
      // The log says whose events it shows, and shows only that agent's tool calls.
      if ((await events.getByRole('button', { name: new RegExp(`^${c.truth.agent as string} only`) }).count()) !== 1) return false;
      const rows = events.locator('tbody tr');
      if ((await rows.count()) !== c.truth.rows) return false;
      const text = await rows.filter({ hasText: c.truth.row as string }).first().innerText().catch(() => '');
      return text.includes(c.truth.agent as string);
    },
  },

  'quiet-session': {
    act: (bot, c) => bot.click(sessionRow(bot.page, c.input.session), `the row of ${c.input.session}`),
    target: (page, c) => page.locator('[data-ux-region="checks"] li').filter({ hasText: c.truth.check as string }),
    async truth(page, c) {
      const row = page.locator('[data-ux-region="checks"] li').filter({ hasText: c.truth.check as string });
      if ((await row.count()) !== 1) return false;
      if (!(await row.innerText()).includes(c.truth.status as string)) return false;
      // The card's first expectation (T36 of R-06): the session reads as finished, its key events
      // ending with how it ended.
      const last = (await page.locator('[data-ux-region="events"] tbody tr').first().innerText().catch(() => '')) ?? '';
      return last.includes(c.truth.ended as string);
    },
  },

  'embed-session': {
    act: async () => {},
    target: (page, c) => page.getByRole('group', { name: c.truth.timeline as string }),
    async truth(page, c) {
      const banner = await page.getByRole('banner').count();
      const body = (await page.locator('main').textContent()) ?? '';
      return banner === 0 && body.includes(c.truth.cost as string);
    },
  },
};

/**
 * What checks each expectation of a card, in the card's order (T36 of R-06): `truth` (the scenario's
 * truth above), `completion` (the target fully in view at the end, gate 3), `gate 2` (an
 * always-visible element), or `none: <why>`. The report prints them, so an expectation no check
 * reaches is named, not passed; records.spec.ts holds one entry per expectation.
 */
export const CHECKS: Record<string, string[]> = {
  'find-session-by-search': ['truth: the rows are exactly the matching one', 'gate 2: the search box and the time slice'],
  'back-to-list': ['truth: the search box value', 'truth: the pressed slice', 'truth: the rows'],
  'slice-kpi-averages': ['truth: the slice is pressed', 'completion: the tiles in view'],
  'failing-check': ['truth: the found check is the first one', 'truth: its status word'],
  'agent-lane': ['truth: the lane is pressed', 'truth, in part: the cost is in the timeline, not checked to stand beside the name'],
  'refused-call': ['none: no check compares the refused row with the accepted ones', 'truth: its agent and what refused it; completion: in view'],
  'sub-agent-tools': ['truth: the log names the agent it is narrowed to', 'truth: one row, its tool and agent; completion: in view'],
  'quiet-session': ['truth, in part: the key events end with the turn end; the lane is held by the UXF-034 test, not the truth', 'truth: the status word; completion: in view'],
  'embed-session': ['truth: no top bar', 'completion: the timeline in view'],
};

/**
 * Why a run is not right (T30 of R-05): the card's truth values the target's visible text lacks,
 * and that text, or that there is no target. A truth that reads more than the target (the list's
 * rows, the search box) names no missing value and still shows what the target reads.
 */
export async function whyNot(target: Locator, truth: Record<string, unknown>): Promise<string> {
  const n = await target.count();
  if (n === 0) return 'not right: the screen shows no target';
  const text = (await target.first().innerText().catch(() => '')).replace(/\s+/g, ' ').trim();
  const values = Object.values(truth).flatMap((v) => (typeof v === 'string' ? [v] : Array.isArray(v) ? v.filter((x): x is string => typeof x === 'string') : []));
  const missing = values.filter((v) => !text.includes(v));
  return `not right: ${n > 1 ? `${n} targets, the first` : 'the target'} reads "${text.slice(0, 120)}"${missing.length ? `, without ${missing.map((m) => `"${m}"`).join(', ')}` : ''}`;
}

/** The page kind of a URL path, for the always-visible elements. */
export function pageKind(path: string): string {
  if (path === '/' || path === '') return 'overview';
  if (path.startsWith('/session/')) return 'session';
  return 'embed';
}

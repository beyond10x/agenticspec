// Gate 5, second half: every scenario can be done with the keyboard alone (Tab, Enter, typing,
// Page Down), and ends with its target in view and showing its truth.

import { expect, test as base, type Locator, type Page } from '@playwright/test';
import { counted } from './network.ts';
import { settle, TYPING_PAUSE_MS, where } from './bot.ts';
import { open } from './harness.ts';
import { adapter, card, SCENARIOS, startOf, variants } from './scenarios.ts';

const test = counted(base);

async function tabTo(page: Page, l: Locator, what: string, key = 'Tab'): Promise<void> {
  for (let i = 0; i < 120; i++) {
    await page.keyboard.press(key);
    if (await l.first().evaluate((el) => el === document.activeElement)) return;
  }
  throw new Error(`Tab never reaches ${what}`);
}

/** The event filters are one radio group (UXF-028): Tab to the chosen one, then the arrows to `name`. */
async function chooseFilter(page: Page, name: string): Promise<void> {
  const events = page.locator('[data-ux-region="events"]');
  await tabTo(page, events.locator('[role="radio"][aria-checked="true"]'), 'the event filters');
  const want = events.getByRole('radio', { name: new RegExp(`^${name}\\b`) });
  for (let i = 0; i < 12 && (await want.getAttribute('aria-checked')) !== 'true'; i++) {
    await page.keyboard.press('ArrowRight');
    await settle(page);
  }
}

async function pageDownTo(page: Page, l: Locator): Promise<void> {
  for (let i = 0; i < 12 && (await where(l)) !== 1; i++) {
    await page.keyboard.press('PageDown');
    await settle(page);
  }
}

const KEYS: Record<string, (page: Page, input: Record<string, string>) => Promise<void>> = {
  async 'find-session-by-search'(page, input) {
    await tabTo(page, page.getByRole('searchbox', { name: 'Search sessions' }), 'the search box');
    await page.keyboard.type(input.search);
    await page.waitForTimeout(TYPING_PAUSE_MS);
  },
  async 'slice-kpi-averages'(page, input) {
    await tabTo(page, page.getByRole('group', { name: 'Time slice' }).getByRole('button', { name: input.slice }), 'the slice');
    await page.keyboard.press('Enter');
  },
  async 'failing-check'(page, input) {
    await tabTo(page, page.getByRole('row').filter({ hasText: input.session }), 'the session row');
    await page.keyboard.press('Enter');
  },
  async 'agent-lane'(page, input) {
    await tabTo(page, page.getByRole('row').filter({ hasText: input.session }), 'the session row');
    await page.keyboard.press('Enter');
    await settle(page);
    await tabTo(page, page.getByRole('button', { name: `Show only ${input.agent}` }), 'the lane');
    await page.keyboard.press('Enter');
  },
  async 'refused-call'(page, input) {
    await tabTo(page, page.getByRole('row').filter({ hasText: input.session }), 'the session row');
    await page.keyboard.press('Enter');
    await settle(page);
    await chooseFilter(page, input.filter);
  },
  async 'sub-agent-tools'(page, input) {
    await tabTo(page, page.getByRole('row').filter({ hasText: input.session }), 'the session row');
    await page.keyboard.press('Enter');
    await settle(page);
    await tabTo(page, page.getByRole('button', { name: `Show only ${input.agent}` }), 'the lane');
    await page.keyboard.press('Enter');
    await settle(page);
    await chooseFilter(page, input.filter);
  },
  async 'quiet-session'(page, input) {
    await tabTo(page, page.getByRole('row').filter({ hasText: input.session }), 'the session row');
    await page.keyboard.press('Enter');
  },
  async 'embed-session'() {},
  async 'back-to-list'(page, input) {
    await tabTo(page, page.getByRole('searchbox', { name: 'Search sessions' }), 'the search box');
    await page.keyboard.type(input.search);
    await page.waitForTimeout(TYPING_PAUSE_MS);
    await settle(page);
    await tabTo(page, page.getByRole('row').filter({ hasText: input.session }), 'the session row');
    await page.keyboard.press('Enter');
    await settle(page);
    await tabTo(page, page.getByRole('link', { name: input.back }), 'the way back', 'Shift+Tab');
    await page.keyboard.press('Enter');
  },
};

const vp = adapter.gating_viewports[0];

// Every scenario on A, and the decision's scenarios on B too (B was never played by keyboard before R-05).
for (const { name, variant } of variants()) {
  test(`${name}${variant === 'B' ? ' on B' : ''} by keyboard`, async ({ page }) => {
    const c = card(name);
    await page.setViewportSize(vp);
    await open(page, startOf(c, variant), adapter.metric_viewport_theme);
    await settle(page);
    await KEYS[name](page, c.input);
    await settle(page);
    const s = SCENARIOS[name];
    const target = s.target(page, c);
    await pageDownTo(page, target);
    expect(await where(target), 'the target is in view').toBe(1);
    expect(await s.truth(page, c), 'the target shows the truth').toBe(true);
  });
}

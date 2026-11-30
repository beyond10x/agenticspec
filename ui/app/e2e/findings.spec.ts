// One regression test per finding of ux/findings (its regression_asset), each written to fail on
// the state the finding was seen on and to pass after its change.

import AxeBuilder from '@axe-core/playwright';
import { expect, test as base, type Page } from '@playwright/test';
import { counted } from './network.ts';
import { settle, shiftObserver, TYPING_PAUSE_MS, where } from './bot.ts';
import { open, type Theme } from './harness.ts';
import { contract } from './layout.ts';

const test = counted(base);

const SESSION = '/session/ses-demo-0001';
const DESK = { width: 1440, height: 900 };

async function violations(page: Page, rules: string[]): Promise<string[]> {
  const r = await new AxeBuilder({ page }).withRules(rules).analyze();
  return r.violations.flatMap((v) => v.nodes.map((n) => `${v.id}: ${n.target.join(' ')}`));
}

async function at(page: Page, path: string, theme: Theme): Promise<void> {
  await page.setViewportSize(DESK);
  await open(page, path, theme);
  await settle(page);
}

test('UXF-001 the event filter chips carry only the attributes of a radio', async ({ page }) => {
  await at(page, SESSION, 'light');
  expect(await violations(page, ['aria-allowed-attr'])).toEqual([]);
});

test('UXF-002 the timeline holds its lane buttons in a group, not an image', async ({ page }) => {
  await at(page, SESSION, 'light');
  expect(await violations(page, ['nested-interactive'])).toEqual([]);
  await expect(page.getByRole('button', { name: 'Show only Sub-agent 1' })).toBeVisible();
});

for (const theme of ['light', 'dark'] as const) {
  test(`UXF-003 muted notes reach 4.5:1 in the ${theme} theme`, async ({ page }) => {
    await at(page, '/', theme);
    const found = await violations(page, ['color-contrast']);
    await page.getByRole('row').filter({ hasText: 'Port the store' }).click();
    await settle(page);
    await page.locator('[data-ux-region="agents"]').getByRole('row').filter({ hasText: 'Sub-agent 1' }).click();
    await settle(page);
    found.push(...(await violations(page, ['color-contrast'])));
    expect(found).toEqual([]);
  });
}

test('UXF-004 no figure note is cut off without its full value', async ({ page }) => {
  for (const vp of [DESK, { width: 1280, height: 720 }]) {
    await page.setViewportSize(vp);
    await open(page, '/', 'light');
    await settle(page);
    expect((await contract(page)).filter((p) => p.startsWith('text cut off'))).toEqual([]);
  }
});

test('UXF-005 the embed page does not jump while it loads', async ({ page }) => {
  await page.addInitScript(shiftObserver);
  await at(page, '/embed/session/ses-demo-0001', 'light');
  await page.waitForTimeout(300);
  const shift = await page.evaluate(() => (window as unknown as { __shift: number }).__shift);
  expect(shift).toBeLessThanOrEqual(0.01);
});

test('UXF-006 with a search the figures and the heading cover the matching sessions', async ({ page }) => {
  await at(page, '/', 'light');
  await page.getByRole('searchbox', { name: 'Search sessions' }).fill('planner');
  await page.waitForTimeout(TYPING_PAUSE_MS);
  await settle(page);
  const sub = (await page.locator('h1 + .sub').textContent()) ?? '';
  expect(sub).toContain('1 session matching');
  const value = (label: string) =>
    page.locator('[data-ux-region="tiles"] .tile').filter({ has: page.locator('.label', { hasText: new RegExp(`^${label}$`) }) }).locator('.value');
  await expect(value('Sessions')).toHaveText('1');
  await expect(value('Cost per session')).toHaveText('$0.38');
});

test('UXF-007 a lane keeps its name whole and its cost at 390x844', async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await open(page, SESSION, 'light');
  await settle(page);
  const timeline = page.locator('[data-ux-region="timeline"]');
  await expect(timeline).toContainText('$0.07');
  const cut = await timeline.locator('text.lane-name').evaluateAll((els) =>
    els.filter((t) => {
      const r = t.getBoundingClientRect();
      const hit = t.parentElement?.querySelector('rect.lane-hit')?.getBoundingClientRect();
      return !!hit && r.right > hit.right + 0.5;
    }).map((t) => t.textContent),
  );
  expect(cut).toEqual([]);
  const size = await timeline.locator('text.lane-meta').first().evaluate((t) => parseFloat(getComputedStyle(t).fontSize));
  expect(size).toBeGreaterThanOrEqual(12);
});

test('UXF-008 Space chooses a lane like Enter and leaves the page where it is', async ({ page }) => {
  await at(page, SESSION, 'light');
  const lane = page.getByRole('button', { name: 'Show only Sub-agent 1' });
  await lane.focus();
  const y = await page.evaluate(() => window.scrollY);
  await page.keyboard.press('Space');
  await settle(page);
  await expect(lane).toHaveAttribute('aria-pressed', 'true');
  expect(await page.evaluate(() => window.scrollY)).toBe(y);
  await at(page, '/', 'light');
  await page.getByRole('row').filter({ hasText: 'Port the store' }).focus();
  await page.keyboard.press('Space');
  await settle(page);
  expect(new URL(page.url()).pathname).toBe(SESSION);
});

test('UXF-009 one name per figure, words for raw names, a singular for one', async ({ page }) => {
  await at(page, '/', 'light');
  const labels = await page.locator('[data-ux-region="tiles"] .label').allTextContents();
  expect(labels).toEqual(expect.arrayContaining(['Cache hit share', 'Waiting on a human', 'Agent working time']));
  await expect(page.locator('h1 + .sub')).toContainText('at API list price');
  await page.getByRole('searchbox', { name: 'Search sessions' }).fill('planner');
  await page.waitForTimeout(TYPING_PAUSE_MS);
  await settle(page);
  await expect(page.locator('[data-ux-region="sessions"] .hint')).toHaveText('1 session');
  await at(page, SESSION, 'light');
  await page.getByRole('radio', { name: /^All/ }).click();
  await settle(page);
  const what = (await page.locator('[data-ux-region="events"] td.what').allTextContents()).join(' | ');
  expect(what).not.toMatch(/SubAgent|\bMain\b(?! agent)|_/);
  const notes = (await page.locator('[data-ux-region="tiles"] .line').allTextContents()).join(' | ');
  expect(notes).not.toMatch(/\b1 secret exposures\b|\b1 busts\b/);
});

test('UXF-010 back to the list keeps the search and the slice', async ({ page }) => {
  await at(page, '/?q=planner&slice=24h', 'light');
  await page.getByRole('row').filter({ hasText: 'Fix the planner' }).click();
  await settle(page);
  const back = page.getByRole('link', { name: '← Sessions' });
  await expect(back).toHaveAttribute('href', '/?q=planner&slice=24h');
  await back.click();
  await settle(page);
  await expect(page.getByRole('searchbox', { name: 'Search sessions' })).toHaveValue('planner');
  await expect(page.getByRole('group', { name: 'Time slice' }).getByRole('button', { name: '24 h' })).toHaveAttribute('aria-pressed', 'true');
  await expect(page.locator('tbody tr')).toHaveCount(1);
});

test('UXF-011 the event log fits a phone and cuts no cell', async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await open(page, SESSION, 'light');
  await settle(page);
  await page.getByRole('radio', { name: /^All/ }).click();
  await settle(page);
  const events = page.locator('[data-ux-region="events"]');
  const fits = await events.evaluate((card) => {
    const table = card.querySelector('table');
    return !!table && table.getBoundingClientRect().right <= card.getBoundingClientRect().right + 0.5;
  });
  expect(fits, 'the table ends inside its card').toBe(true);
  const cut = await events.locator('td').evaluateAll((tds) =>
    tds.filter((td) => td.scrollWidth > td.clientWidth + 1 && !td.getAttribute('title')).map((td) => td.textContent?.trim()),
  );
  expect(cut).toEqual([]);
});

test('UXF-012 a check says what it counted and an unsure verdict in words', async ({ page }) => {
  await at(page, SESSION, 'light');
  const status = (await page.locator('[data-ux-region="checks"] .status').allTextContents()).map((t) => t.replace(/\s+/g, ' ').trim());
  expect(status).toEqual(['Found · 1 match', 'Not certain · 1 possible match', 'Passed']);
});

// UXF-013 and UXF-021 closed on decision R-03-D1, answered A: the timeline stands above the Agents and
// Checks row, and the address parameter of B is gone.
test('UXF-013 decided A (R-03-D1): the timeline stands above the checks, with or without ?layout=b', async ({ page }) => {
  const top = (region: string) => page.locator(`[data-ux-region="${region}"]`).evaluate((el) => el.getBoundingClientRect().top);
  for (const path of [SESSION, `${SESSION}?layout=b`]) {
    await at(page, path, 'light');
    expect(await top('timeline'), path).toBeLessThan(await top('checks'));
  }
});

test('UXF-014 the arrow keys read the marks of a focused lane', async ({ page }) => {
  await at(page, SESSION, 'light');
  const lane = page.getByRole('button', { name: 'Show only Main agent' });
  const tip = page.locator('[data-ux-region="timeline"] .tip');
  await lane.focus();
  await page.keyboard.press('ArrowRight');
  await expect(tip).toBeVisible();
  const first = await tip.locator('.tip-title').textContent();
  expect(first).toMatch(/\d{2}:\d{2}:\d{2}/);
  await page.keyboard.press('ArrowRight');
  await expect(tip.locator('.tip-title')).not.toHaveText(first ?? '');
  await page.keyboard.press('Escape');
  await expect(tip).toHaveCount(0);
  await expect(lane).toHaveAttribute('aria-pressed', 'false');
});

test('UXF-015 a trend line names its period and scale and leaves the label one line', async ({ page }) => {
  for (const vp of [DESK, { width: 1280, height: 720 }]) {
    await page.setViewportSize(vp);
    await open(page, '/?slice=24h', 'light');
    await settle(page);
    const tiles = page.locator('[data-ux-region="tiles"] .tile');
    const lines = await tiles.locator('.label').evaluateAll((els) =>
      els.filter((e) => e.getBoundingClientRect().height > parseFloat(getComputedStyle(e).fontSize) * 2).map((e) => e.textContent),
    );
    expect(lines, `labels on two lines at ${vp.width}x${vp.height}`).toEqual([]);
    const tops = await tiles.locator('.value').evaluateAll((els) => [...new Set(els.map((e) => Math.round(e.getBoundingClientRect().top)))]);
    expect(tops.length, 'the values of a row stand on one line').toBeLessThanOrEqual(Math.ceil((await tiles.count()) / 6));
    const names = await tiles.getByRole('img').evaluateAll((els) => els.map((e) => e.getAttribute('aria-label') ?? ''));
    expect(names.length).toBeGreaterThan(0);
    for (const n of names) expect(n).toMatch(/ per 2 h over the last 24 h, on a scale from 0 to \S+/);
  }
});

test('UXF-017 the agent table says wall time, the word the tiles use beside working time', async ({ page }) => {
  await at(page, SESSION, 'light');
  const heads = await page.locator('[data-ux-region="agents"] th').allTextContents();
  expect(heads).not.toContain('Active');
  expect(heads).toContain('Wall time');
  await expect(page.locator('[data-ux-region="tiles"]')).toContainText('of wall time');
});

test('UXF-016 on a phone the search box stays where it is while the page loads and the user types', async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await page.addInitScript(() => {
    // Every element that moves, outside the list whose rows are the answer.
    const w = window as unknown as { __moved: string[] };
    w.__moved = [];
    new PerformanceObserver((list) => {
      for (const e of list.getEntries() as unknown as { sources: { node?: Node; previousRect: DOMRect; currentRect: DOMRect }[] }[]) {
        for (const src of e.sources) {
          const el = src.node instanceof Element ? src.node : src.node?.parentElement;
          if (!el || el.closest('[data-ux-region="sessions"]') || src.previousRect.y === src.currentRect.y) continue;
          w.__moved.push(`${el.tagName.toLowerCase()}.${el.className} ${Math.round(src.previousRect.y)} to ${Math.round(src.currentRect.y)}`);
        }
      }
    }).observe({ type: 'layout-shift', buffered: true });
  });
  await open(page, '/', 'light');
  await settle(page);
  const box = page.getByRole('searchbox', { name: 'Search sessions' });
  const top = () => box.evaluate((el) => el.getBoundingClientRect().top);
  const before = await top();
  await box.fill('planner');
  await page.waitForTimeout(TYPING_PAUSE_MS);
  await settle(page);
  await expect(page.locator('h1 + .sub')).toContainText('1 session matching');
  expect(await top()).toBe(before);
  // The list getting shorter is the answer; the rest of the page holds still, at load and while typing.
  expect(await page.evaluate(() => (window as unknown as { __moved: string[] }).__moved)).toEqual([]);
});

for (const [path, vp] of [
  ['/embed/session/ses-demo-0001', { width: 1440, height: 900 }],
  ['/embed/session/ses-demo-0001', { width: 1280, height: 720 }],
  ['/embed/session/ses-demo-0001', { width: 1920, height: 1080 }],
  ['/session/ses-demo-0002', { width: 1280, height: 720 }],
  ['/session/ses-demo-0002', { width: 390, height: 844 }],
] as const) {
  test(`UXF-018 and UXF-020 every time label of the axis stays inside the chart, ${path} at ${vp.width}x${vp.height}`, async ({ page }) => {
    await page.setViewportSize(vp);
    await open(page, path, 'light');
    await settle(page);
    const out = await page.locator('[data-ux-region="timeline"] svg[role="group"]').evaluate((svg) => {
      const b = svg.getBoundingClientRect();
      return Array.from(svg.querySelectorAll('text.tick'))
        .filter((t) => {
          const r = t.getBoundingClientRect();
          return r.right > b.right + 0.5 || r.left < b.left - 0.5;
        })
        .map((t) => t.textContent);
    });
    expect(out).toEqual([]);
  });
}

test('UXF-023 at 1024x768 the Agents table keeps an agent and its model on one line each', async ({ page }) => {
  await page.setViewportSize({ width: 1024, height: 768 });
  await open(page, SESSION, 'light');
  await settle(page);
  const wrapped = await page.locator('[data-ux-region="agents"] tbody td:first-child > div').evaluateAll((els) =>
    els.filter((e) => e.getBoundingClientRect().height > parseFloat(getComputedStyle(e).fontSize) * 2).map((e) => e.textContent),
  );
  expect(wrapped).toEqual([]);
});

test('UXF-019 on a phone the lane of Sub-agent 1 is in view when the session opens', async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await open(page, SESSION, 'light');
  await settle(page);
  expect(await where(page.getByRole('button', { name: 'Show only Sub-agent 1' }))).toBe(1);
  await expect(page.locator('.head .hero-value')).toBeInViewport();
});

for (const vp of [{ width: 1024, height: 768 }, { width: 900, height: 900 }, { width: 1280, height: 720 }]) {
  test(`UXF-031 the six figure tiles of a session fill their rows evenly at ${vp.width}x${vp.height}`, async ({ page }) => {
    await page.setViewportSize(vp);
    await open(page, SESSION, 'light');
    await settle(page);
    const tops = await page.locator('[data-ux-region="tiles"] > .tile').evaluateAll((els) => els.map((e) => Math.round(e.getBoundingClientRect().top)));
    const rows = [...new Set(tops)].map((t) => tops.filter((x) => x === t).length);
    expect(new Set(rows).size, `tiles per row: ${rows.join(' + ')}`).toBe(1);
    if (vp.width >= 1024) expect(rows).toEqual([6]);
  });
}

test('UXF-025 on a phone a row of the event log says which agent it is about', async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await open(page, SESSION, 'light');
  await settle(page);
  await page.locator('[data-ux-region="events"]').getByRole('radio', { name: /^Decisions\b/ }).click();
  await settle(page);
  const refused = page.locator('[data-ux-region="events"] tbody tr').filter({ hasText: 'Refuse' });
  expect(await refused.innerText()).toContain('Sub-agent 1');
  expect((await contract(page)).filter((p) => !p.startsWith('svg text'))).toEqual([]);
});

test('UXF-026 the note "1 refused" opens the decisions of the event log with the refused one in view', async ({ page }) => {
  await at(page, SESSION, 'light');
  const note = page.locator('[data-ux-region="tiles"]').getByRole('button', { name: '1 refused' });
  await note.click({ timeout: 5000 });
  await settle(page);
  const events = page.locator('[data-ux-region="events"]');
  await expect(events.getByRole('radio', { name: /^Decisions\b/ })).toHaveAttribute('aria-checked', 'true');
  expect(await where(events.locator('tbody tr').filter({ hasText: 'Refuse' }))).toBe(1);
});

for (const way of ['the back link', 'the browser'] as const) {
  test(`UXF-022 back on the list by ${way}, the keyboard goes on from the row of the session left`, async ({ page }) => {
    await at(page, '/?q=planner&slice=24h', 'light');
    await page.getByRole('row').filter({ hasText: 'Fix the planner' }).click();
    await settle(page);
    if (way === 'the back link') await page.getByRole('link', { name: '← Sessions' }).click();
    else await page.goBack();
    await settle(page);
    await expect(page.getByRole('row').filter({ hasText: 'Fix the planner' })).toBeFocused();
  });
}

test('UXF-024 a session within one minute shows one time, a longer one a range', async ({ page }) => {
  const meta = page.locator('.head .meta .num');
  await at(page, '/session/ses-demo-0002', 'light');
  await expect(meta).toHaveText('Nov 20, 10:00');
  await at(page, SESSION, 'light');
  await expect(meta).toHaveText('Nov 20, 09:00 – 09:20');
});

// UXF-027: no two time labels of the axis print over each other, on the embed and the session
// page, of Port the store and of Read the logs (R-06, report review § 2 item 1, at 1024 px), at every
// width from 960 to 1920 px in 32 px steps; the end of the session keeps its label.
for (const [path, end] of [
  ['/embed/session/ses-demo-0001', '09:20'],
  [SESSION, '09:20'],
  ['/embed/session/ses-demo-0003', '11:00'],
  ['/session/ses-demo-0003', '11:00'],
] as const) {
  test(`UXF-027 the axis labels of ${path} never print over each other`, async ({ page }) => {
    await at(page, path, 'light');
    const found: string[] = [];
    for (let w = 960; w <= 1920; w += 32) {
      await page.setViewportSize({ width: w, height: 900 });
      await settle(page);
      const labels = await page.locator('[data-ux-region="timeline"] svg[role="group"] text.tick').evaluateAll((els) =>
        els.map((e) => ({ text: e.textContent ?? '', l: e.getBoundingClientRect().left, r: e.getBoundingClientRect().right })),
      );
      for (let i = 1; i < labels.length; i++) {
        if (labels[i].l < labels[i - 1].r) found.push(`${w} px: ${labels[i - 1].text} over ${labels[i].text}`);
      }
      if (!labels.at(-1)?.text.startsWith(end)) found.push(`${w} px: the last label is ${labels.at(-1)?.text}`);
    }
    expect(found).toEqual([]);
  });
}

test('UXF-032 the Agents table says a refused tool call beside the agent\'s tool calls, as the list does', async ({ page }) => {
  await at(page, SESSION, 'light');
  const row = page.locator('[data-ux-region="agents"] tbody tr').filter({ hasText: 'Sub-agent 1' });
  await expect(row).toContainText('1 · 1 refused');
  await expect(page.locator('[data-ux-region="agents"] tbody tr').filter({ hasText: 'Main agent' })).not.toContainText('refused');
});

// UXF-033: a check's line says what the check looks for, so a passed check does not read as if the
// condition had happened.
for (const [path, check] of [['/session/ses-demo-0003', 'Waiting on human'], [SESSION, 'Refused then retried']] as const) {
  test(`UXF-033 the passed check ${check} says what it looks for, not that it happened`, async ({ page }) => {
    await at(page, path, 'light');
    const row = page.locator('[data-ux-region="checks"] li').filter({ hasText: check });
    await expect(row.locator('.status')).toHaveText('Passed');
    await expect(row.locator('.about')).toHaveText(/^Looks for: /);
  });
}

// UXF-028: the event filters are a radio group: one Tab stop (the chosen filter), and the arrow
// keys, Home and End move the choice and the focus, wrapping at the ends.
test('UXF-028 the event filters are one Tab stop and the arrow keys move the choice', async ({ page }) => {
  await at(page, SESSION, 'light');
  const events = page.locator('[data-ux-region="events"]');
  const radios = events.getByRole('radio');
  const stops = await radios.evaluateAll((els) => els.filter((e) => (e as HTMLElement).tabIndex >= 0).map((e) => e.textContent?.trim()));
  expect(stops, 'Tab stops among the filters').toHaveLength(1);
  const radio = (name: string) => events.getByRole('radio', { name: new RegExp(`^${name}\\b`) });
  await radio('Key events').focus();
  await page.keyboard.press('ArrowRight');
  await settle(page);
  await expect(radio('All')).toHaveAttribute('aria-checked', 'true');
  await expect(radio('All')).toBeFocused();
  await page.keyboard.press('End');
  await settle(page);
  await expect(radios.last()).toHaveAttribute('aria-checked', 'true');
  await expect(radios.last()).toBeFocused();
  await page.keyboard.press('ArrowRight');
  await settle(page);
  await expect(radio('Key events')).toHaveAttribute('aria-checked', 'true');
  await page.keyboard.press('ArrowLeft');
  await settle(page);
  await expect(radios.last()).toHaveAttribute('aria-checked', 'true');
  await page.keyboard.press('Home');
  await settle(page);
  await expect(radio('Key events')).toBeFocused();
});

// UXF-029: a filter changes the rows of the event log, never where its columns stand.
for (const vp of [{ width: 1280, height: 720 }, { width: 1024, height: 768 }, { width: 1920, height: 1080 }]) {
  test(`UXF-029 the event log's columns stay put at each filter, ${vp.width}x${vp.height}`, async ({ page }) => {
    await page.setViewportSize(vp);
    await open(page, SESSION, 'light');
    await settle(page);
    const events = page.locator('[data-ux-region="events"]');
    const heads = () => events.locator('thead th').evaluateAll((els) => els.map((e) => Math.round(e.getBoundingClientRect().left)).join(' '));
    const first = await heads();
    const moved: string[] = [];
    for (const name of ['All', 'Prompts', 'Decisions', 'Tool calls', 'Model turns', 'Key events']) {
      await events.getByRole('radio', { name: new RegExp(`^${name}\\b`) }).click();
      await settle(page);
      const now = await heads();
      if (now !== first) moved.push(`${name}: ${now} against ${first}`);
    }
    expect(moved).toEqual([]);
    expect((await contract(page)).filter((p) => !p.startsWith('svg text'))).toEqual([]);
  });
}

// UXF-035: a tool call that a decision refused says so in its row, in the refusal's colour, in the
// Tool calls view and with the agent chosen; a call that ran does not.
test('UXF-035 a refused tool call reads as refused in the Tool calls view', async ({ page }) => {
  await at(page, SESSION, 'light');
  const events = page.locator('[data-ux-region="events"]');
  await events.getByRole('radio', { name: /^Tool calls\b/ }).click();
  await settle(page);
  const row = (tool: string) => events.locator('tbody tr').filter({ hasText: tool });
  await expect(row('Bash').locator('td.what')).toHaveText('Bash · refused');
  await expect(row('Bash').locator('td.what')).toHaveClass(/\bbad\b/);
  await expect(row('Read').locator('td.what')).toHaveText('Read');
  await page.getByRole('button', { name: 'Show only Sub-agent 1' }).click();
  await settle(page);
  await expect(row('Bash').locator('td.what')).toHaveText('Bash · refused');
});

// UXF-034: a session of one model turn draws its turn on the lane, and its key events end with the
// turn end, so it reads as finished, not as a prompt nothing followed.
test('UXF-034 a one-turn session shows its turn on the lane and ends its key events with the turn end', async ({ page }) => {
  await at(page, '/session/ses-demo-0003', 'light');
  const widths = await page.locator('[data-ux-region="timeline"] path.ctx').evaluateAll((els) => els.map((e) => (e as SVGGraphicsElement).getBBox().width));
  expect(widths.length, 'a context wash per lane').toBeGreaterThan(0);
  for (const w of widths) expect(w, 'the width of the context wash').toBeGreaterThanOrEqual(4);
  const events = page.locator('[data-ux-region="events"]');
  await expect(events.getByRole('radio', { name: /^Key events\b/ })).toHaveAttribute('aria-checked', 'true');
  await expect(events.locator('tbody tr').first()).toContainText('Turn end');
});

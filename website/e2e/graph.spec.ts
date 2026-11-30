// The rendered page of a large architecture: a graph larger than its view opens at the larger of
// Fit and 75 %, so a part name is drawn at 10 px or more, and the view pans; Fit makes it whole;
// at its natural size it is panned by keyboard; it is zoomed with tools a keyboard reaches; a
// small one opens at its natural size; the parts table on the first screen, and a page that does
// not overflow a phone. The 37-part fixture's page is rendered by scripts/check-site.sh into
// target/site-ux/large-37.html (agenticspec sim render), from
// crates/agenticspec-render/tests/fixtures/large-37.yaml; the other pages are the site's own.

import AxeBuilder from '@axe-core/playwright';
import {existsSync} from 'node:fs';
import {expect, test as base, type Frame, type Page} from '@playwright/test';
import {counted} from '../../ui/app/e2e/network.ts';
import {OUT, ROOT, adapter, open} from './site';

const test = counted(base);

const FIXTURE = `${OUT}large-37.html`;

async function fixture(page: Page, width: number, height: number): Promise<void> {
  expect(existsSync(FIXTURE), `${FIXTURE} is rendered by scripts/check-site.sh`).toBe(true);
  await page.setViewportSize({width, height});
  await page.goto(`file://${FIXTURE}?theme=light`, {waitUntil: 'load'});
}

/** The graph's drawn width, natural width and the drawn size of a part name, in CSS px. */
async function graph(page: Page | Frame): Promise<{drawn: number; natural: number; name: number; view: number}> {
  return page.evaluate(() => {
    const svg = document.querySelector('svg.graph') as SVGSVGElement;
    const drawn = svg.getBoundingClientRect().width;
    const natural = svg.viewBox.baseVal.width;
    const name = svg.querySelector('text.name') as SVGTextElement;
    const view = (document.querySelector('.graph-view') as HTMLElement).clientWidth;
    return {drawn, natural, name: (parseFloat(getComputedStyle(name).fontSize) * drawn) / natural, view};
  });
}

/** The architecture frame of a docs page, loaded in the light theme the tests open. The served
 * page's frame names ?theme=dark until hydration points it at ?theme=light, so the frame loads
 * twice; on a loaded machine the first document can be whole before the second replaces it. */
async function architecture(page: Page): Promise<Frame> {
  const frame = await (await page.locator('main iframe').first().elementHandle())?.contentFrame();
  expect(frame, 'the architecture frame').toBeTruthy();
  await frame!.waitForURL(/[?&]theme=light(&|$)/);
  await frame!.locator('svg.graph').waitFor();
  return frame!;
}

async function tabTo(page: Page, label: string, key = 'Tab'): Promise<void> {
  for (let i = 0; i < 60; i++) {
    await page.keyboard.press(key);
    if ((await page.evaluate(() => document.activeElement?.getAttribute('aria-label') ?? '')) === label) return;
  }
  throw new Error(`Tab never reaches ${label}`);
}

/** Whether the drawn graph lies whole inside its view, and how much of the view's room it fills
 * in the dimension that binds (1: it touches the card's width or the view's highest). */
async function whole(page: Page | Frame): Promise<{inside: boolean; fill: number}> {
  return page.evaluate(() => {
    const view = document.querySelector('.graph-view') as HTMLElement;
    const v = view.getBoundingClientRect();
    const s = (document.querySelector('svg.graph') as SVGSVGElement).getBoundingClientRect();
    const inside = s.left >= v.left - 0.5 && s.right <= v.right + 0.5 && s.top >= v.top - 0.5 && s.bottom <= v.bottom + 0.5;
    const high = parseFloat(getComputedStyle(view).maxHeight);
    return {inside, fill: Math.max(s.width / v.width, s.height / high)};
  });
}

test('the 37-part graph opens at 75 %: a part name readable, the view pans, Fit makes it whole', async ({page}) => {
  await fixture(page, 1280, 800);
  await expect(page.locator('.zoom-level')).toHaveText('75 %');
  const g = await graph(page);
  expect(g.natural).toBeGreaterThan(g.view);
  expect(g.name, 'a part name is drawn at 10 px or more').toBeGreaterThanOrEqual(10);
  expect(Math.abs(g.drawn - 0.75 * g.natural)).toBeLessThan(1);
  await expect(page.locator('.graph-tools')).toBeVisible();
  await expect(page.locator('.graph-view')).toHaveAttribute('tabindex', '0');
  await page.getByRole('button', {name: 'Fit the whole graph'}).click();
  const w = await whole(page);
  expect(w.inside, 'the whole graph is in its view').toBe(true);
  expect(w.fill).toBeGreaterThan(0.9);
  await expect(page.locator('.zoom-level')).not.toHaveText('75 %');
});

// The site's workstation page (1002 x 614 at its natural size), opened as a file: at 1280 x 800
// its view has 840 px of room, Fit is 0.838, above the floor of 0.75; at 1120 x 800 the room is
// 680 px, Fit 0.679, below it.
const WORKSTATION = `${ROOT}website/static/architectures/workstation.html`;

async function workstation(page: Page, width: number, height: number): Promise<void> {
  await page.setViewportSize({width, height});
  await page.goto(`file://${WORKSTATION}?theme=light`, {waitUntil: 'load'});
}

test('a graph whose Fit is above 75 % opens at Fit, whole in its view', async ({page}) => {
  await workstation(page, 1280, 800);
  await expect(page.locator('.zoom-level')).toHaveText('84 %');
  const g = await graph(page);
  expect(g.natural).toBeGreaterThan(g.view);
  expect(g.drawn / g.natural).toBeGreaterThan(0.75);
  const w = await whole(page);
  expect(w.inside, 'the whole graph is in its view').toBe(true);
  expect(w.fill).toBeGreaterThan(0.9);
});

test('until a zoom tool is used, a resized view opens again by the same rule', async ({page}) => {
  await workstation(page, 1280, 800);
  await expect(page.locator('.zoom-level')).toHaveText('84 %');
  await page.setViewportSize({width: 1120, height: 800});
  await expect(page.locator('.zoom-level')).toHaveText('75 %');
  const g = await graph(page);
  expect(Math.abs(g.drawn - 0.75 * g.natural)).toBeLessThan(1);
  expect(g.drawn, 'wider than its view').toBeGreaterThan(g.view);
  await expect(page.locator('.graph-view')).toHaveAttribute('tabindex', '0');
  await page.setViewportSize({width: 1280, height: 800});
  await expect(page.locator('.zoom-level')).toHaveText('84 %');
  const w = await whole(page);
  expect(w.inside, 'the whole graph is in its view again').toBe(true);
  expect(w.fill).toBeGreaterThan(0.9);
  expect((await graph(page)).drawn / g.natural).toBeGreaterThan(0.75);
});

test('at actual size the 37-part graph is drawn at its natural size and pans to its last part', async ({page}) => {
  await fixture(page, 1280, 800);
  await page.getByRole('button', {name: 'Actual size'}).click();
  const g = await graph(page);
  expect(g.natural).toBeGreaterThan(g.view);
  expect(Math.abs(g.drawn - g.natural)).toBeLessThan(1);
  expect(g.name).toBeCloseTo(13.5, 1);
  const view = page.locator('.graph-view');
  await expect(view).toHaveAttribute('tabindex', '0');
  await view.focus();
  await page.keyboard.press('ArrowRight');
  await expect.poll(() => view.evaluate((v) => v.scrollLeft)).toBeGreaterThan(0);
  await view.evaluate((v) => (v.scrollLeft = v.scrollWidth));
  const last = await page.evaluate(() => {
    const v = (document.querySelector('.graph-view') as HTMLElement).getBoundingClientRect();
    const right = Math.max(...[...document.querySelectorAll('svg.graph .nodes > .node')].map((n) => n.getBoundingClientRect().right));
    return {right, edge: v.right};
  });
  expect(last.right).toBeLessThanOrEqual(last.edge + 1);
});

test('actual size, fit and zoom in work by Tab and Enter', async ({page}) => {
  await fixture(page, 1280, 800);
  await tabTo(page, 'Actual size');
  await page.keyboard.press('Enter');
  let g = await graph(page);
  expect(Math.abs(g.drawn - g.natural)).toBeLessThan(1);
  await tabTo(page, 'Fit the whole graph', 'Shift+Tab');
  await page.keyboard.press('Enter');
  g = await graph(page);
  const w = await whole(page);
  expect(w.inside).toBe(true);
  expect(w.fill).toBeGreaterThan(0.9);
  await tabTo(page, 'Zoom in', 'Shift+Tab');
  await page.keyboard.press('Enter');
  expect((await graph(page)).drawn).toBeGreaterThan(g.drawn);
});

test('at 1366x768 the parts table is on the first screen and a part opens from it', async ({page}) => {
  await fixture(page, 1366, 768);
  const table = page.locator('.parts-card');
  const box = await table.boundingBox();
  expect(box && box.y < 768 - 120, 'the parts table starts on the first screen').toBe(true);
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= document.documentElement.clientWidth)).toBe(true);
  await page.getByRole('button', {name: 'gateway', exact: true}).click();
  await expect(page.locator('.detail[data-detail="gateway"]')).toBeVisible();
  await page.locator('select[data-link-filter]').selectOption('gateway');
  await expect(page.locator('.links-table tbody tr:visible')).toHaveCount(13);
  const axe = await new AxeBuilder({page}).withTags(adapter.axe_tags).analyze();
  expect(axe.violations.map((v) => `${v.id}: ${v.nodes.length}`)).toEqual([]);
});

test('a small architecture opens at its natural size with no zoom tools', async ({page}) => {
  await page.setViewportSize({width: 1280, height: 800});
  await open(page, '/docs/architectures/solo', 'light');
  const frame = await architecture(page);
  const g = await graph(frame);
  expect(Math.abs(g.drawn - g.natural)).toBeLessThan(1);
  await expect(frame.locator('.graph-tools')).toBeHidden();
});

test('the workstation page at 390 px overflows nothing and shows its whole header', async ({page}) => {
  await page.setViewportSize({width: 390, height: 844});
  await open(page, '/docs/architectures/workstation', 'light');
  const frame = await architecture(page);
  const r = await frame.evaluate(() => {
    const doc = document.documentElement;
    const inside = (sel: string) => {
      const el = document.querySelector(sel);
      if (!el) return `${sel} missing`;
      const b = el.getBoundingClientRect();
      return b.left >= 0 && b.right <= doc.clientWidth + 0.5 ? 'ok' : `${sel} runs ${Math.round(b.left)}..${Math.round(b.right)} past ${doc.clientWidth}`;
    };
    return {scroll: doc.scrollWidth, client: doc.clientWidth, parts: ['header.top h1', 'header.top .summary', 'header.top .facts'].map(inside)};
  });
  expect(r.scroll).toBeLessThanOrEqual(r.client);
  expect(r.parts).toEqual(['ok', 'ok', 'ok']);
});

// A render model page with collapsed regions (crates/agenticspec-render/tests/fixtures/
// collapsed-regions.json, rendered into target/site-ux/collapsed-regions.html by scripts/check-site.sh):
// a region's card opens it in place and its control closes it, by pointer and by keyboard.
const COLLAPSED = `${OUT}collapsed-regions.html`;

async function collapsed(page: Page): Promise<void> {
  expect(existsSync(COLLAPSED), `${COLLAPSED} is rendered by scripts/check-site.sh`).toBe(true);
  await page.setViewportSize({width: 1280, height: 800});
  await page.goto(`file://${COLLAPSED}?theme=light`, {waitUntil: 'load'});
}

test('a collapsed region opens in place by click and closes by its control, with no serious axe finding', async ({page}) => {
  await collapsed(page);
  const graphEl = page.locator('.graph-view svg.graph');
  await expect(graphEl.locator('[data-part="edge"]')).toHaveCount(0);
  await page.getByRole('button', {name: 'Open region gateway, 3 nodes'}).click();
  await expect(graphEl.locator('[data-part="edge"]')).toHaveCount(1);
  await expect(page.getByRole('button', {name: 'Close region gateway'})).toBeFocused();
  const axe = await new AxeBuilder({page}).withTags(adapter.axe_tags).analyze();
  expect(axe.violations.filter((v) => v.impact === 'serious' || v.impact === 'critical').map((v) => `${v.id}: ${v.nodes.length}`)).toEqual([]);
  await page.getByRole('button', {name: 'Close region gateway'}).click();
  await expect(graphEl.locator('[data-part="edge"]')).toHaveCount(0);
  await expect(page.getByRole('button', {name: 'Open region gateway, 3 nodes'})).toBeFocused();
});

test('a collapsed region and the one inside it open and close by Enter and Space', async ({page}) => {
  await collapsed(page);
  await tabTo(page, 'Open region agents, 5 nodes');
  await page.keyboard.press('Enter');
  await expect(page.getByRole('button', {name: 'Close region agents'})).toBeFocused();
  await tabTo(page, 'Open region workers, 3 nodes');
  await page.keyboard.press(' ');
  await expect(page.locator('.graph-view svg.graph [data-part="w1"]')).toHaveCount(1);
  await expect(page.getByRole('button', {name: 'Close region workers'})).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(page.getByRole('button', {name: 'Open region workers, 3 nodes'})).toBeFocused();
  await expect(page.getByRole('button', {name: 'Close region agents'})).toHaveCount(1);
});

// One regression test per finding of ux/site/findings (its regression_asset), each written to fail
// on the site the finding was seen on and to pass after its change. A finding still open is
// marked test.fail with its id: the gate stays green and the debt stays visible, and the test
// turns red the day the defect is gone, so the mark goes with the fix. SUF-001's asset is the
// frame check of e2e/pages.spec.ts under `docusaurus serve`, and the test below on a host with
// the layout of GitHub Pages.

import {readFileSync} from 'node:fs';
import AxeBuilder from '@axe-core/playwright';
import {expect, test as base, type Page} from '@playwright/test';
import {counted} from '../../ui/app/e2e/network.ts';
import {settle, where} from './bot';
import {frameProblems, watchFrames} from './frames';
import {overflow} from './layout';
import {pagesHost} from './pages-host';
import {adapter, open, sitemapPaths, type Viewport} from './site';

const test = counted(base);

const DESK = {width: 1440, height: 900};

/** The KPIs the catalogue page draws, from the data file its component reads. */
const KPIS: {id: string; kind: string; unit: string; direction: string}[] = JSON.parse(readFileSync(`${__dirname}/../src/generated/kpis.json`, 'utf8')).kpis;

async function at(page: Page, path: string, vp: Viewport = DESK): Promise<void> {
  await page.setViewportSize(vp);
  await open(page, path, 'light');
  await settle(page);
}

test('SUF-001 every architecture frame shows its architecture on a host with the layout of GitHub Pages', async ({page}) => {
  const host = await pagesHost();
  try {
    const statuses = watchFrames(page);
    await page.setViewportSize(DESK);
    const problems: string[] = [];
    const paths = sitemapPaths().filter((p) => p.startsWith('/docs/architectures/'));
    expect(paths.length).toBeGreaterThan(0);
    for (const path of paths) {
      await page.goto(`${host.origin}${adapter.base_path}${path}`, {waitUntil: 'load'});
      await settle(page);
      problems.push(...(await frameProblems(page, statuses)).map((p) => `${path}: ${p}`));
    }
    expect(problems).toEqual([]);
  } finally {
    await host.close();
  }
});

test('SUF-002 an architecture page links to its Marked places from its first screen', async ({page}) => {
  await at(page, '/docs/architectures/author-reviewer');
  const link = page.locator('main').getByRole('link', {name: 'Marked places', exact: true});
  expect(await where(link), 'a link to Marked places is in the first screen').toBe(1);
});

test('SUF-003 the layer map shows the harness card in its first screen at 1440x900', async ({page}) => {
  test.fail(true, 'SUF-003 decided A (S-04 decision): the map keeps one row per layer, so the harness card is below the first screen');
  await at(page, '/docs/blocks');
  expect(await where(page.locator('.as-map').getByRole('link', {name: /^harness\b/}))).toBe(1);
});

test('SUF-004 a filter chip of the KPI catalogue names its label and its count apart', async ({page}) => {
  await at(page, '/docs/kpis-catalogue');
  const names = await page.locator('.as-kpis__chips').getByRole('button').evaluateAll((bs) => bs.map((b) => (b as HTMLElement).innerText.replace(/\s+/g, ' ').trim()));
  const fused = (await page.locator('.as-kpis__chips').ariaSnapshot()).split('\n').filter((l) => /button "[^"]*[a-z]\d+"/.test(l));
  expect(names.length).toBeGreaterThan(0);
  expect(fused, 'accessible names such as "gate34"').toEqual([]);
});

// The bound was 30 (28 presses on 2026-11-30); M27 adds ModelPolicy, NameSession, RegisterModelPolicy
// and RequestRoute to the harness page contents, which puts KPIs at 32. Decision D-p2, 2026-11-30:
// taken on default; the bound holds the new count with 2 to spare.
test('SUF-005 from the skip link the KPIs entry of the harness page contents is within 34 Tab presses', async ({page}) => {
  await at(page, '/docs/blocks/4-agent/harness');
  await page.keyboard.press('Tab');
  await page.keyboard.press('Enter');
  const toc = page.locator('.table-of-contents').getByRole('link', {name: 'KPIs', exact: true});
  let tabs = 0;
  let reached = false;
  while (tabs < 34 && !reached) {
    await page.keyboard.press('Tab');
    tabs += 1;
    reached = await toc.evaluateAll((els) => (els as Element[]).includes(document.activeElement as Element));
  }
  console.log(`SUF-005: the KPIs entry of the harness contents after ${tabs} Tab presses, ${tabs + 2} key presses with the skip link`);
  expect(reached, 'the KPIs entry of the contents has focus within 34 Tab presses').toBe(true);
});

test('SUF-006 the KPI catalogue table does not scroll sideways at 1024x768 and 768x1024, and each row still says its kind, unit and better', async ({page}) => {
  const out: string[] = [];
  for (const vp of [{width: 1024, height: 768}, {width: 768, height: 1024}]) {
    await at(page, '/docs/kpis-catalogue', vp);
    out.push(...(await overflow(page)).filter((p) => p.includes('as-kpis__scroll')).map((p) => `${vp.width}x${vp.height} ${p}`));
    // The first row's own words on the screen: its kind, its unit and the direction that is better.
    const row = page.locator('.as-kpis tbody tr').first();
    const id = ((await row.locator('code').first().textContent()) ?? '').trim();
    const kpi = KPIS.find((k) => k.id === id);
    expect(kpi, `the first row ${id} is a KPI of the catalogue`).toBeTruthy();
    const words = await row.innerText();
    for (const w of [kpi!.kind, kpi!.unit, `${kpi!.direction} is better`]) if (!words.includes(w)) out.push(`${vp.width}x${vp.height} the first row does not show "${w}"`);
  }
  expect(out).toEqual([]);
});

test('SUF-007 no table or lifecycle of the harness page scrolls sideways at 1024x768', async ({page}) => {
  await at(page, '/docs/blocks/4-agent/harness', {width: 1024, height: 768});
  expect((await overflow(page)).filter((p) => p.startsWith('scrolls sideways'))).toEqual([]);
});

test('SUF-008 a lifecycle diagram that scrolls on a phone can be reached by keyboard', async ({page}) => {
  await at(page, '/docs/blocks/4-agent/harness', {width: 390, height: 844});
  // The region attributes are set after hydration, when a ResizeObserver has measured the box. On a
  // loaded machine that comes after the load event: wait for it (at most 20 s), then let the checks
  // below report what is still missing.
  await page
    .waitForFunction(
      () =>
        Array.from(document.querySelectorAll('main *')).every((el) => {
          const s = getComputedStyle(el);
          const scrolls = (s.overflowX === 'auto' || s.overflowX === 'scroll') && el.scrollWidth > el.clientWidth + 1;
          return !scrolls || el.closest('pre') !== null || (el as HTMLElement).tabIndex === 0;
        }),
      undefined,
      {timeout: 20_000},
    )
    .catch(() => undefined);
  const r = await new AxeBuilder({page}).withRules(['scrollable-region-focusable']).analyze();
  expect(r.violations.flatMap((v) => v.nodes.map((n) => n.target.join(' ')))).toEqual([]);
  // Each box that scrolls sideways is a region named for what it holds, so the focus says where it is.
  const unnamed = await page.locator('main').evaluate((m) =>
    Array.from(m.querySelectorAll('*'))
      .filter((el) => {
        const s = getComputedStyle(el);
        return (s.overflowX === 'auto' || s.overflowX === 'scroll') && el.scrollWidth > el.clientWidth + 1 && !el.closest('pre');
      })
      .filter((el) => el.getAttribute('role') !== 'region' || !el.getAttribute('aria-label') || (el as HTMLElement).tabIndex !== 0)
      .map((el) => el.className),
  );
  expect(unnamed, 'boxes that scroll sideways without a focusable named region').toEqual([]);
});

test('SUF-009 (decided A) on a phone the layer map scrolls sideways in its frame only: a named region the keyboard reaches, accepted by the contract, the page still', async ({page}) => {
  await at(page, '/docs/blocks', {width: 390, height: 844});
  const frame = page.locator('.as-map__frame');
  expect(await frame.evaluate((el) => el.scrollWidth > el.clientWidth + 1), 'the map is wider than its frame at 390x844').toBe(true);
  // The region attributes come after hydration, when a ResizeObserver has measured the box (as in SUF-008).
  await expect(frame).toHaveAttribute('role', 'region', {timeout: 20_000});
  await expect(frame).toHaveAttribute('aria-label', 'Layer map');
  await expect(frame).toHaveAttribute('tabindex', '0');
  const all = await overflow(page);
  expect(all.filter((p) => p.startsWith('page scrolls')), 'the page itself does not scroll sideways').toEqual([]);
  expect(all.filter((p) => p.includes('as-map__frame')), 'the contract accepts the frame by the adapter\'s scroll_boxes').toEqual([]);
});

test('SUF-010 the links of the menu end inside its drawer at 768x1024', async ({page}) => {
  await at(page, '/', {width: 768, height: 1024});
  await page.getByRole('button', {name: 'Toggle navigation bar'}).click();
  await settle(page);
  const link = page.getByRole('navigation', {name: 'Main'}).getByRole('link', {name: 'Building blocks', exact: true});
  const fits = await link.evaluate((el) => {
    const drawer = el.closest('.navbar-sidebar');
    return !!drawer && el.getBoundingClientRect().right <= drawer.getBoundingClientRect().right + 0.5;
  });
  expect(fits, 'the link ends inside the drawer').toBe(true);
});

test('SUF-011 the site title in the open menu is not cut off at 768x1024', async ({page}) => {
  await at(page, '/', {width: 768, height: 1024});
  await page.getByRole('button', {name: 'Toggle navigation bar'}).click();
  await settle(page);
  expect((await overflow(page)).filter((p) => p.startsWith('text cut off'))).toEqual([]);
});

/** The smallest computed font size of each selector's matches in `main`, below 14 px only. */
async function under14(page: Page, selectors: string[]): Promise<string[]> {
  return page.locator('main').evaluate((m, sels) => {
    const out: string[] = [];
    for (const sel of sels) {
      const els = Array.from(m.querySelectorAll(sel)).filter((el) => (el as HTMLElement).offsetParent !== null);
      if (!els.length) {
        out.push(`${sel}: none on the page`);
        continue;
      }
      const min = Math.min(...els.map((el) => parseFloat(getComputedStyle(el).fontSize)));
      if (min < 13.95) out.push(`${sel}: ${min.toFixed(2)} px`);
    }
    return out;
  }, selectors);
}

test('SUF-013 the gate marker and the KPI table cells are at least 14 px at 1440x900', async ({page}) => {
  await at(page, '/docs/kpis-catalogue');
  const catalogue = await under14(page, ['.as-kpis .as-tag--gate', '.as-kpis .as-tag--planned', '.as-kpis thead th', '.as-kpis thead button', '.as-kpis tbody td', '.as-kpis tbody td code', '.as-chip small']);
  await at(page, '/docs/blocks/4-agent/harness');
  const block = await under14(page, ['article table th', 'article table td', 'article table td code']);
  await at(page, '/docs/architectures/author-reviewer');
  const arch = await under14(page, ['article table th', 'article table td', 'article .as-tag--marked']);
  expect([...catalogue, ...block.map((b) => `harness ${b}`), ...arch.map((a) => `author-reviewer ${a}`)]).toEqual([]);
});

/** The code elements (`sel`) of the article's tables that hold one word and still run over more than one line. */
async function brokenCode(page: Page, sel: string): Promise<string[]> {
  return page.locator('main article').evaluate(
    (a, s) =>
      Array.from(a.querySelectorAll(s))
        .filter((c) => !/\s/.test((c.textContent ?? '').trim()) && (c as HTMLElement).offsetParent !== null && c.getClientRects().length > 1)
        .map((c) => (c.textContent ?? '').trim()),
    sel,
  );
}

async function brokenOnBlockPages(page: Page, sel: string): Promise<string[]> {
  const broken: string[] = [];
  for (const vp of adapter.gating_viewports) {
    for (const path of ['/docs/blocks/4-agent/harness', '/docs/blocks/7-collaboration/trigger']) {
      await at(page, path, vp);
      broken.push(...[...new Set(await brokenCode(page, sel))].map((c) => `${vp.width}x${vp.height} ${path}: ${c}`));
    }
  }
  return broken;
}

test('SUF-015 a linked type name in a table of the harness or trigger page never breaks inside the name at the gating viewports', async ({page}) => {
  expect(await brokenOnBlockPages(page, 'table td a > code'), 'linked type names broken inside the name').toEqual([]);
});

/**
 * The parts of the article's table code that run over more than one line: a part is the text
 * between two spaces or break points (`<wbr>`), so a name may break between its words
 * (`Compaction` `Did` `Not` `Shrink`) and never inside one.
 */
async function brokenParts(page: Page): Promise<string[]> {
  return page.locator('main article').evaluate((a) => {
    const out: string[] = [];
    for (const c of Array.from(a.querySelectorAll('table code'))) {
      if ((c as HTMLElement).offsetParent === null) continue;
      const walker = document.createTreeWalker(c, NodeFilter.SHOW_TEXT);
      for (let n = walker.nextNode(); n; n = walker.nextNode()) {
        const text = n.textContent ?? '';
        for (const m of text.matchAll(/\S+/g)) {
          const r = document.createRange();
          r.setStart(n, m.index ?? 0);
          r.setEnd(n, (m.index ?? 0) + m[0].length);
          const lines = new Set(Array.from(r.getClientRects()).filter((x) => x.width > 0).map((x) => Math.round(x.top)));
          if (lines.size > 1) out.push(`${(c.textContent ?? '').trim()} ("${m[0]}")`);
        }
      }
    }
    return out;
  });
}

test('SUF-015 no code in a table of the harness or trigger page breaks inside a word at the gating viewports', async ({page}) => {
  const broken: string[] = [];
  for (const vp of adapter.gating_viewports) {
    for (const path of ['/docs/blocks/4-agent/harness', '/docs/blocks/7-collaboration/trigger']) {
      await at(page, path, vp);
      broken.push(...[...new Set(await brokenParts(page))].map((c) => `${vp.width}x${vp.height} ${path}: ${c}`));
    }
  }
  expect(broken, 'code broken inside a word').toEqual([]);
});

test('SUF-016 the Building blocks page states one number of blocks and layers', async ({page}) => {
  await at(page, '/docs/blocks');
  const text = await page.locator('main').innerText();
  const counts = [...text.matchAll(/(\d+) blocks in (\d+) layers/g)].map((m) => `${m[1]} blocks in ${m[2]} layers`);
  expect(counts.length, 'the header and the text both state the count').toBeGreaterThanOrEqual(2);
  expect([...new Set(counts)], 'every count on the page is the same').toHaveLength(1);
});

test('SUF-017 the ToolCall lifecycle names its end states in visible text', async ({page}) => {
  await at(page, '/docs/blocks/4-agent/harness');
  const fig = page.locator('figure.as-life').filter({has: page.getByRole('img', {name: /^Lifecycle of ToolCall:/})});
  const words = await fig.evaluate((f) => Array.from(f.querySelectorAll(':scope > :not(div), :scope > div > :not(svg)')).map((e) => (e as HTMLElement).innerText).join(' '));
  expect(words).toMatch(/Ends in/);
  for (const s of ['Completed', 'CouldNotRead', 'Denied', 'Failed']) expect(words, `end state ${s} in words`).toContain(s);
});

test('SUF-019 the ladder page does not scroll sideways as a page at the measured viewports', async ({page}) => {
  const wide: string[] = [];
  for (const vp of adapter.measured_viewports) {
    await at(page, '/docs/ladder', vp);
    wide.push(...(await overflow(page)).filter((p) => p.startsWith('page scrolls') || p.startsWith('runs past')).slice(0, 2).map((p) => `${vp.width}x${vp.height} ${p}`));
  }
  expect(wide).toEqual([]);
});

test('SUF-026 B behind its flag (S-06 decision): with tables drawn as rows, no table of the harness, trigger and model pages scrolls sideways at 390x844, and each cell names its column', async ({page}) => {
  // B is off unless the reader's browser holds the flag (`?tables=rows` sets it); A stays the site.
  await page.addInitScript(() => localStorage.setItem('as-tables', 'rows'));
  const out: string[] = [];
  for (const path of ['/docs/blocks/4-agent/harness', '/docs/blocks/7-collaboration/trigger', '/docs/blocks/2-intelligence/model']) {
    await at(page, path, {width: 390, height: 844});
    out.push(...(await overflow(page)).filter((p) => p.includes('b10x-table-wrap')).map((p) => `${path}: ${p}`));
    const unlabelled = await page.locator('main article .b10x-table-wrap td').evaluateAll((tds) => tds.filter((td) => !td.getAttribute('data-label')).length);
    if (unlabelled) out.push(`${path}: ${unlabelled} cell(s) without the name of their column`);
  }
  expect(out).toEqual([]);
});

test('SUF-030 the state and transition names of the harness, trigger and deployment lifecycles are drawn at 14 px or more at 1440x900', async ({page}) => {
  const small: string[] = [];
  for (const path of ['/docs/blocks/4-agent/harness', '/docs/blocks/7-collaboration/trigger', '/docs/blocks/9-composition/deployment']) {
    await at(page, path);
    // The size on the screen: the font size times the scale of the drawing in its box.
    const sizes = await page.locator('figure.as-life svg').evaluateAll((svgs) =>
      // A drawing the container query hides (the other layout of the same lifecycle) is not on the screen.
      svgs.filter((svg) => svg.getBoundingClientRect().width > 0).flatMap((svg) => {
        const s = svg as SVGSVGElement;
        const scale = s.getBoundingClientRect().width / (s.viewBox.baseVal?.width || s.getBoundingClientRect().width);
        return Array.from(s.querySelectorAll('.as-life__node text, .as-life__label')).map((t) => ({
          text: t.textContent ?? '',
          px: parseFloat(getComputedStyle(t).fontSize) * scale,
        }));
      }),
    );
    expect(sizes.length, `${path} draws a lifecycle`).toBeGreaterThan(0);
    small.push(...sizes.filter((x) => x.px < 13.95).slice(0, 3).map((x) => `${path}: "${x.text}" at ${x.px.toFixed(1)} px`));
  }
  expect(small).toEqual([]);
});

test('SUF-031 at 1440x900 the sidebar shows the link of the page that is open, on the deployment and author-reviewer pages', async ({page}) => {
  test.fail(true, 'SUF-031 open: waits for a decision (S-06 triage): showing the link costs reading load on the KPI catalogue at 1280x800');
  const out: string[] = [];
  for (const path of ['/docs/blocks/9-composition/deployment', '/docs/architectures/author-reviewer']) {
    await at(page, path);
    const link = page.getByRole('navigation', {name: 'Docs sidebar'}).locator('a[aria-current="page"]');
    const g = await where(link);
    if (g !== 1) out.push(`${path}: the sidebar link of the page is not in view (glance ${g})`);
  }
  expect(out).toEqual([]);
});

test('SUF-029 at 1440x900 the ladder page links the building blocks from its first two screens', async ({page}) => {
  await at(page, '/docs/ladder');
  const top = await page
    .locator('main article a[href$="/docs/blocks"]')
    .first()
    .evaluate((a) => a.getBoundingClientRect().top + window.scrollY);
  expect(top, 'the first link to the building blocks, in px from the top of the page').toBeLessThan(2 * DESK.height);
});

/** The boxes of `path` that scroll sideways at each gating viewport. */
async function boxesAtGating(page: Page, path: string): Promise<string[]> {
  const out: string[] = [];
  for (const vp of adapter.gating_viewports) {
    await at(page, path, vp);
    out.push(...(await overflow(page)).filter((p) => p.startsWith('scrolls sideways')).map((p) => `${vp.width}x${vp.height} ${path}: ${p}`));
  }
  return out;
}

test('SUF-020 the rule table of the scenarios page does not scroll sideways at the gating viewports', async ({page}) => {
  expect(await boxesAtGating(page, '/docs/scenarios')).toEqual([]);
});

test('SUF-020 no box of the deployment page scrolls sideways at the gating viewports', async ({page}) => {
  expect(await boxesAtGating(page, '/docs/blocks/9-composition/deployment')).toEqual([]);
});

test('SUF-020 every end state of the Deployment lifecycle is drawn inside its box at the gating viewports and at 1024x768', async ({page}) => {
  const cut: string[] = [];
  for (const vp of [...adapter.gating_viewports, {width: 1024, height: 768}]) {
    await at(page, '/docs/blocks/9-composition/deployment', vp);
    const fig = page.locator('figure.as-life').filter({has: page.getByRole('img', {name: /^Lifecycle of Deployment:/})});
    const out = await fig.evaluate((f) => {
      const frame = f.querySelector('.as-life__frame')!.getBoundingClientRect();
      return Array.from(f.querySelectorAll('svg .as-life__node--terminal'))
        .filter((g) => (g as SVGGElement).getBoundingClientRect().width > 0)
        .filter((g) => { const r = g.getBoundingClientRect(); return r.left < frame.left - 0.5 || r.right > frame.right + 0.5; })
        .map((g) => g.textContent ?? '');
    });
    cut.push(...out.map((s) => `${vp.width}x${vp.height}: ${s}`));
  }
  expect(cut, 'end states cut by the edge of the lifecycle box').toEqual([]);
});

test('SUF-020 the table of the architectures as a whole on the catalog page does not scroll sideways at the gating viewports', async ({page}) => {
  test.fail(true, 'SUF-020 open: the catalog table');
  expect(await boxesAtGating(page, '/docs/catalog')).toEqual([]);
});

test('SUF-022 with block authority and gate chosen, the KPI catalogue names both filters in words and the gate chip counts the rows left', async ({page}) => {
  await at(page, '/docs/kpis-catalogue');
  await page.getByRole('combobox', {name: 'Block'}).selectOption({label: '6 · authority'});
  await page.locator('.as-kpis__chips').getByRole('button', {name: /^gate \d+ KPIs?$/}).click();
  const line = page.locator('.as-kpis').getByText(/^Filters:/);
  await expect(line, 'a line that names the filters').toBeVisible();
  const words = await line.innerText();
  for (const w of ['authority', 'gate']) expect(words, `the filter line names ${w}`).toContain(w);
  await expect(page.locator('.as-kpis').getByRole('button', {name: 'Clear filters'}), 'a control that clears the filters').toBeVisible();
  await expect(page.locator('.as-kpis__chips').getByRole('button', {name: 'gate 3 KPIs', exact: true}), 'the gate chip counts the 3 rows of authority').toBeVisible();
});

test('SUF-025 the result count of the KPI catalogue is at least 14 px in the body text colour at 1440x900', async ({page}) => {
  await at(page, '/docs/kpis-catalogue');
  expect(await under14(page, ['.as-kpis__count'])).toEqual([]);
  const [count, body] = await page.evaluate(() => [getComputedStyle(document.querySelector('.as-kpis__count')!).color, getComputedStyle(document.querySelector('.as-kpis__what p')!).color]);
  expect(count, 'the count has the colour of the body text of the table').toBe(body);
});

test('SUF-028 the sidebar names the deployment guide by its title, and the guide links the deployment block from its first screen', async ({page}) => {
  await at(page, '/docs/ladder');
  const entry = page.getByRole('navigation', {name: 'Docs sidebar'}).locator('a[href$="/docs/deployment"]');
  expect((await entry.innerText()).trim()).toBe('Deploying an architecture');
  await at(page, '/docs/deployment');
  const link = page.locator('main article').locator('a[href*="/docs/blocks/9-composition/deployment"]').first();
  expect(await where(link), 'a link to the deployment block in the first screen').toBe(1);
});

test('SUF-023 every status chip of the KPI catalogue reads the words of the status cells', async ({page}) => {
  await at(page, '/docs/kpis-catalogue');
  const cells = new Set(await page.locator('.as-kpis tbody tr').evaluateAll((trs) => trs.map((tr) => (tr.lastElementChild as HTMLElement).innerText.trim())));
  const chips = await page.locator('.as-kpis__group[aria-label="Status"] .as-chip').evaluateAll((bs) =>
    bs.map((b) => Array.from(b.childNodes).filter((n) => n.nodeType === Node.TEXT_NODE).map((n) => n.textContent).join('').trim()),
  );
  expect(chips.length).toBeGreaterThan(0);
  expect(chips.filter((c) => !cells.has(c)), 'chip words that no status cell reads').toEqual([]);
});

test('SUF-024 every count of every layer map card is inside its card at 1440x900', async ({page}) => {
  await at(page, '/docs/blocks');
  const out = await page.locator('.as-map .as-card').evaluateAll((cards) =>
    cards.flatMap((c) => {
      const r = c.getBoundingClientRect();
      return Array.from(c.querySelectorAll('.as-card__meta > span'))
        .filter((s) => { const b = s.getBoundingClientRect(); return b.right > r.right - 1 || b.bottom > r.bottom - 1; })
        .map((s) => `${c.querySelector('.as-card__name')?.textContent}: ${(s as HTMLElement).innerText}`);
    }),
  );
  expect(out, 'counts that run past the edge of their card').toEqual([]);
});

/** The row of a Types table whose anchor is `id`: its top against the navbar's bottom, and whether it is drawn apart from another row of its stripe. */
async function targetRow(page: Page, id: string): Promise<{below: boolean; marked: boolean}> {
  return page.evaluate((anchor) => {
    const row = document.getElementById(anchor)?.closest('tr');
    if (!row) return {below: false, marked: false};
    const look = (el: Element) => { const s = getComputedStyle(el); return `${s.backgroundColor} ${s.boxShadow} ${s.outlineStyle}`; };
    // A row of the same parity, so the striping of the table does not count as a mark.
    const rows = Array.from(row.parentElement?.children ?? []);
    const i = rows.indexOf(row);
    const other = rows.find((r, j) => j !== i && j % 2 === i % 2);
    const bar = document.querySelector('.navbar')?.getBoundingClientRect().bottom ?? 0;
    return {below: row.getBoundingClientRect().top >= bar, marked: !!other && look(row) !== look(other)};
  }, id);
}

test('SUF-018 a type link lands its row below the navbar and marks it, on the same page and on the page of another block', async ({page}) => {
  await at(page, '/docs/blocks/2-intelligence/model');
  await page.locator('main article').getByRole('link', {name: 'TokenPrice', exact: true}).first().click();
  await page.waitForURL((u) => u.hash === '#type-tokenprice');
  await settle(page);
  expect(await targetRow(page, 'type-tokenprice'), 'TokenPrice on the model page').toEqual({below: true, marked: true});
  await page.locator('main article').getByRole('link', {name: 'Usage', exact: true}).first().click();
  await page.waitForURL((u) => u.pathname.endsWith('/0-foundation/shared') && u.hash === '#type-usage');
  await settle(page);
  expect(await targetRow(page, 'type-usage'), 'Usage on the shared page').toEqual({below: true, marked: true});
});

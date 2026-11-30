import { readFileSync } from 'node:fs';
import path from 'node:path';
import { expect, test as base, type Page } from '@playwright/test';
import { counted } from '../../app/e2e/network.ts';
import { carrying, countsAt, LARGE_EVENTS, type Replay, type Run } from './replay.ts';

const test = counted(base);

// The page of `agenticspec sim run --events`, served by global-setup.ts: its replay controls, the
// counters of each part and the links that carry at the time on the scrubber, held against the
// replay.json beside it.

function url(rel: string): string {
  return new URL(rel, process.env.SIM_PAGE_URL).href;
}

function replayOf(dir: string): Replay {
  return JSON.parse(readFileSync(path.join(process.env.SIM_PAGE_DIR ?? '', dir, 'replay.json'), 'utf8')) as Replay;
}

type Shown = Record<string, { queue: number; busy: number; spend: number }>;

async function open(page: Page, dir: string): Promise<void> {
  await page.goto(url(`${dir}/`));
  await expect(page.locator('#replay')).toHaveAttribute('data-state', 'ready');
}

async function scrub(page: Page, t: number): Promise<void> {
  await page.locator('[data-replay-time]').evaluate((el, v) => {
    (el as HTMLInputElement).value = String(v);
    el.dispatchEvent(new Event('input', { bubbles: true }));
  }, t);
}

async function shown(page: Page): Promise<Shown> {
  return page.locator('#replay tr[data-replay-part]').evaluateAll((rows) =>
    Object.fromEntries(
      rows.map((r) => [
        r.getAttribute('data-replay-part') ?? '',
        {
          queue: Number(r.getAttribute('data-queue')),
          busy: Number(r.getAttribute('data-busy')),
          spend: Number(r.getAttribute('data-spend')),
        },
      ]),
    ),
  );
}

async function marks(page: Page): Promise<{ from: string; to: string; on: boolean }[]> {
  return page.locator('svg.graph .edge[data-from][data-to]').evaluateAll((edges) =>
    edges.map((e) => ({
      from: e.getAttribute('data-from') ?? '',
      to: e.getAttribute('data-to') ?? '',
      on: e.hasAttribute('data-carrying'),
    })),
  );
}

function expected(run: Run, t: number): Shown {
  return Object.fromEntries(Object.keys(run.parts).map((p) => [p, countsAt(run, p, t)]));
}

const AT = [0, 0.07, 0.19, 0.33, 0.5, 0.61, 0.78, 0.93, 1];

test('the page has play, pause, a speed, a scrubber and a choice of exactly the runs of replay.json', async ({ page }) => {
  const replay = replayOf('small');
  await open(page, 'small');
  const box = page.locator('#replay');
  await expect(box.getByRole('button', { name: 'Play' })).toBeVisible();
  await expect(box.getByRole('button', { name: 'Pause' })).toBeVisible();
  expect(await box.locator('[data-replay-speed] option').count()).toBeGreaterThanOrEqual(3);
  const range = box.locator('input[type=range][data-replay-time]');
  await expect(range).toHaveAttribute('min', '0');
  await expect(range).toHaveAttribute('max', String(replay.horizon_seconds));
  const options = await box.locator('[data-replay-run] option').allTextContents();
  expect(options).toEqual(
    replay.runs.map((r) => `${r.label} · seed ${r.seed_index + 1}${r.events ? ' · events.jsonl' : ''}`),
  );
  expect(replay.runs.length).toBeGreaterThanOrEqual(4);
});

test('scrubbed to a time, each part shows the queue, busy count and spend of replay.json', async ({ page }) => {
  const replay = replayOf('small');
  await open(page, 'small');
  let busy = 0;
  for (const [i, run] of replay.runs.entries()) {
    await page.locator('[data-replay-run]').selectOption(String(i));
    for (const f of AT) {
      const t = f * replay.horizon_seconds;
      await scrub(page, t);
      const want = expected(run, t);
      expect(await shown(page), `${run.label} seed ${run.seed_index} at ${t} s`).toEqual(want);
      busy += Object.values(want).filter((c) => c.busy > 0).length;
    }
  }
  expect(busy).toBeGreaterThan(0);
});

test('a link carries a mark exactly while a crossing of it spans the time', async ({ page }) => {
  const replay = replayOf('small');
  await open(page, 'small');
  let on = 0;
  for (const [i, run] of replay.runs.entries()) {
    await page.locator('[data-replay-run]').selectOption(String(i));
    for (const f of AT) {
      const t = f * replay.horizon_seconds;
      await scrub(page, t);
      const got = await marks(page);
      expect(got.length).toBeGreaterThan(0);
      for (const m of got) {
        expect(m.on, `${m.from} → ${m.to} at ${t} s`).toBe(carrying(run, m.from, m.to, t));
        on += Number(m.on);
      }
    }
  }
  expect(on).toBeGreaterThan(0);
});

test('played from 0 to a time, the counters equal those of a scrub to that time', async ({ page }) => {
  const replay = replayOf('small');
  await open(page, 'small');
  const box = page.locator('#replay');
  await box.locator('[data-replay-speed]').selectOption({ label: '1 h/s' });
  await box.getByRole('button', { name: 'Play' }).click();
  await expect
    .poll(async () => Number(await box.getAttribute('data-t')), { timeout: 20_000 })
    .toBeGreaterThan(replay.horizon_seconds * 0.25);
  await box.getByRole('button', { name: 'Pause' }).click();
  await expect(box).toHaveAttribute('data-state', 'paused');
  const t = Number(await box.getAttribute('data-t'));
  expect(t).toBeLessThan(replay.horizon_seconds);
  const played = await shown(page);
  const playedMarks = await marks(page);
  await scrub(page, 0);
  await scrub(page, t);
  expect(await shown(page)).toEqual(played);
  expect(await marks(page)).toEqual(playedMarks);
  const run = replay.runs.find((r) => r.events) as Run;
  expect(played).toEqual(expected(run, t));
});

test('without replay.json the page shows the graph, the per-part KPIs and the timeline and no replay controls', async ({ page }) => {
  await page.goto(url('plain/'));
  await expect(page.locator('svg.graph')).toBeVisible();
  await expect(page.locator('#replay')).toHaveCount(0);
  await expect(page.locator('#agenticspec-replay')).toHaveCount(0);
  await expect(page.getByRole('heading', { name: 'Timeline' })).toBeVisible();
  expect(await page.locator('[data-per-part="worker"]').count()).toBeGreaterThan(0);
});

test('a run of 94,473 events plays to its end at the highest speed', async ({ page }) => {
  const replay = replayOf('large');
  const run = replay.runs[0];
  const records =
    Object.values(run.parts).reduce((n, s) => n + s.counts.length, 0) + run.crossings.length;
  expect(records).toBe(LARGE_EVENTS);
  await open(page, 'large');
  const box = page.locator('#replay');
  const speeds = box.locator('[data-replay-speed] option');
  await box.locator('[data-replay-speed]').selectOption({ index: (await speeds.count()) - 1 });
  await box.getByRole('button', { name: 'Play' }).click();
  // The hang guard: a run that does not reach its end within 30 s fails here.
  await expect(box).toHaveAttribute('data-state', 'ended', { timeout: 30_000 });
  expect(Number(await box.getAttribute('data-t'))).toBe(replay.horizon_seconds);
  expect(await shown(page)).toEqual(expected(run, replay.horizon_seconds));
});

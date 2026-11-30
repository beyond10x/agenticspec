import { spawn, type ChildProcess } from 'node:child_process';
import { request } from 'node:http';
import path from 'node:path';
import { expect, test as base } from '@playwright/test';
import { counted } from '../../app/e2e/network.ts';
import { carrying, countsAt, type Run } from './replay.ts';

const test = counted(base);

// The page `agenticspec sim run --live` serves while the simulator runs, over the fixture
// experiment: the simulator is held after its first N events (AGENTICSPEC_SIM_LIVE_HOLD), the test
// reads those N events and their replay records from the feed itself, and the page must show the
// values of exactly those records at the time of the last one.

const root = path.resolve(import.meta.dirname, '../../..');
const TOKEN = 'sim-live-test';
const HELD = 60;

interface Message {
  id: string;
  event: string;
  data: string;
}

/** `sim run --live` of the fixture, held after `held` events; resolves with the process and its address. */
async function startLive(held: number, out: string): Promise<{ child: ChildProcess; url: string }> {
  const bin = path.join(root, 'target/debug/agenticspec');
  const child = spawn(
    bin,
    ['sim', 'run', path.join(root, 'ui/sim-page/fixture/experiment.yaml'), '--out', out, '--threads', '2', '--live', '--pace', '1000000000'],
    {
      env: { ...process.env, AGENTICSPEC_SIM_LIVE_HOLD: String(held), AGENTICSPEC_UI_TOKEN: TOKEN },
      stdio: ['ignore', 'ignore', 'pipe'],
    },
  );
  const url = await new Promise<string>((resolve, reject) => {
    let text = '';
    const timer = setTimeout(() => reject(new Error(`no live address: ${text}`)), 30_000);
    child.stderr?.on('data', (b: Buffer) => {
      text += b.toString();
      const m = /agenticspec sim: live on (http:\/\/127\.0\.0\.1:\d+\/)/.exec(text);
      if (m) {
        clearTimeout(timer);
        resolve(m[1]);
      }
    });
    child.on('exit', (code) => reject(new Error(`exited ${code}: ${text}`)));
  });
  return { child, url };
}

/** The first `n` messages of a stream of the feed, read with the token. */
function firstOf(url: string, stream: string, n: number): Promise<Message[]> {
  return new Promise((resolve, reject) => {
    const req = request(
      new URL(`ingress/operator/scopes/replay-fixture/api/channels/${stream}`, url),
      { headers: { Authorization: `Bearer ${TOKEN}`, Accept: 'text/event-stream' } },
      (res) => {
        const got: Message[] = [];
        let buf = '';
        res.setEncoding('utf8');
        res.on('data', (chunk: string) => {
          buf += chunk;
          let at: number;
          while ((at = buf.indexOf('\n\n')) >= 0) {
            const block = buf.slice(0, at);
            buf = buf.slice(at + 2);
            const m: Message = { id: '', event: 'message', data: '' };
            const data: string[] = [];
            for (const line of block.split('\n')) {
              if (line.startsWith('id: ')) m.id = line.slice(4);
              else if (line.startsWith('event: ')) m.event = line.slice(7);
              else if (line.startsWith('data: ')) data.push(line.slice(6));
            }
            if (!data.length) continue;
            m.data = data.join('\n');
            got.push(m);
            if (got.length === n) {
              req.destroy();
              resolve(got);
              return;
            }
          }
        });
      },
    );
    req.setTimeout(30_000, () => req.destroy(new Error(`${stream}: fewer than ${n} events in 30 s`)));
    req.on('error', reject);
    req.end();
  });
}

/** The run the messages make: each part's counts and spend and the crossings, as received. */
function runOf(messages: Message[]): { run: Run; last: number } {
  const run: Run = { variant: 0, label: 'baseline', seed_index: 0, seed: 0, events: false, parts: {}, crossings: [] };
  let last = 0;
  for (const m of messages) {
    const at = m.data.indexOf('\n');
    const line = JSON.parse(m.data.slice(0, at)) as { t_seconds: number };
    const records = JSON.parse(m.data.slice(at + 1)) as Pick<Run, 'parts' | 'crossings'>;
    last = line.t_seconds;
    for (const [name, s] of Object.entries(records.parts)) {
      const into = (run.parts[name] ??= { counts: [], spend: [] });
      into.counts.push(...s.counts);
      into.spend.push(...s.spend);
    }
    run.crossings.push(...records.crossings);
  }
  return { run, last };
}

test('held after its first events, the live page shows the values of the records received at the time of the last one', async ({ page }, info) => {
  const { child, url } = await startLive(HELD, path.join(root, 'target/sim-page', `live-${info.workerIndex}`));
  try {
    const messages = await firstOf(url, 'baseline', HELD);
    expect(messages.map((m) => Number(m.id))).toEqual(Array.from({ length: HELD }, (_, i) => i + 1));
    const { run, last } = runOf(messages);
    await page.goto(url);
    const box = page.locator('#replay');
    await expect(box).toHaveAttribute('data-received', String(HELD), { timeout: 20_000 });
    await expect(box).toHaveAttribute('data-live', 'streaming');

    // The scrubber ends at the time of the last event received, and the page shows that time.
    const range = box.locator('input[type=range][data-replay-time]');
    expect(Number(await range.getAttribute('max'))).toBe(last);
    expect(Number(await box.getAttribute('data-t'))).toBe(last);

    const rows = await box.locator('tr[data-replay-part]').evaluateAll((list) =>
      Object.fromEntries(
        list.map((r) => [
          r.getAttribute('data-replay-part') ?? '',
          { queue: Number(r.getAttribute('data-queue')), busy: Number(r.getAttribute('data-busy')), spend: Number(r.getAttribute('data-spend')) },
        ]),
      ),
    );
    const want = Object.fromEntries(Object.keys(run.parts).map((p) => [p, countsAt(run, p, last)]));
    expect(rows).toEqual(want);
    expect(Object.values(want).some((c) => c.queue + c.busy > 0)).toBe(true);

    // A link carries a mark exactly while a received crossing spans that time: none past it.
    const edges = await page.locator('svg.graph .edge[data-from][data-to]').evaluateAll((list) =>
      list.map((e) => ({ from: e.getAttribute('data-from') ?? '', to: e.getAttribute('data-to') ?? '', on: e.hasAttribute('data-carrying') })),
    );
    expect(edges.length).toBeGreaterThan(0);
    for (const e of edges) expect(e.on, `${e.from} → ${e.to}`).toBe(carrying(run, e.from, e.to, last));
  } finally {
    child.kill('SIGKILL');
  }
});

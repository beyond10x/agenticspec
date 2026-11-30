// The network half of the work count of a local browser step (scripts/work-count.sh): every
// resource the pages load, once per address with its type and bytes, and the requests every page
// sends, per worker into $WORK_DIR/net-<worker>-<pid>.json, which e2e/work.ts holds against the
// step's baseline.
// Without WORK_DIR (on the forge, or a run without the counter) the test is returned unchanged.
//
// Every browser suite of the repository extends its `test` with it: the app here, the docs site
// (website/e2e), the studio (crates/agenticstudio/e2e) and the gallery (ui/views/gallery/e2e).
// Each has its own copy of Playwright, so this file imports none: it names the few methods it
// calls, and nothing of e2e/work.ts, which the CommonJS suite of the site could not load.

import { mkdirSync, writeFileSync } from 'node:fs';

/** Requests sent and bytes received, per page or per type of resource. */
export type Tally = Record<string, { requests: number; bytes: number }>;

/** Each resource loaded, by its path and query: its type and its bytes. */
export type Resources = Record<string, { type: string; bytes: number }>;

interface Sizes {
  responseBodySize: number;
}
interface Pageish {
  url(): string;
  mainFrame(): unknown;
}
interface Request {
  url(): string;
  resourceType(): string;
  isNavigationRequest(): boolean;
  frame(): { page(): Pageish } & object;
  sizes(): Promise<Sizes>;
  response(): Promise<{ headers(): Record<string, string> } | null>;
}
interface Context {
  on(event: 'request' | 'requestfinished', listener: (r: Request) => void): unknown;
}
type Use<T> = (value: T) => Promise<void>;

/** A page by its path and query: the port of the test server changes from run to run. */
export function pathKey(url: string): string {
  try {
    const u = new URL(url);
    if (u.protocol !== 'http:' && u.protocol !== 'https:' && u.protocol !== 'file:') return url.split(/[?#]/)[0];
    return `${u.pathname}${u.search}`;
  } catch {
    return url;
  }
}

const tally: Tally = {};
const resources: Resources = {};

/**
 * Notes a resource in `into`: its largest size, and one type whichever load came first. A resource
 * loaded as two types (a preload, then the script) keeps the one that is not `other`, else the first
 * by name.
 */
export function note(into: Resources, key: string, type: string, bytes: number): void {
  const seen = into[key];
  if (!seen) {
    into[key] = { type, bytes };
    return;
  }
  seen.bytes = Math.max(seen.bytes, bytes);
  if (seen.type === 'other' || (type !== 'other' && type < seen.type)) seen.type = type;
}

/** The page a request belongs to when it is sent: a navigation of a main frame names its own address. */
function pageOf(r: Request): string {
  try {
    const frame = r.frame();
    const page = frame.page();
    return pathKey(r.isNavigationRequest() && page.mainFrame() === frame ? r.url() : page.url());
  } catch {
    return '(worker)';
  }
}

/**
 * The bytes of a response: its declared length, which a copy from the browser's cache declares as
 * the server did, else the body that crossed the wire.
 */
async function bytesOf(r: Request): Promise<number> {
  const declared = (await r.response())?.headers()['content-length'];
  if (declared !== undefined && /^\d+$/.test(declared)) return Number(declared);
  return (await r.sizes()).responseBodySize;
}

/**
 * Counts every request a page sends, a copy from the browser's cache included, by the page it was
 * sent from, and every resource loaded, once per address. A speculative prefetch (`<link
 * rel="prefetch">`, which the docs site adds for the links in view) is left out: whether it is sent
 * before the test moves on depends on the host's speed, and the load it prepares is counted when a
 * page makes it. So is an address of the page itself (`data:`, `blob:`).
 */
function watch(context: Context): Promise<unknown>[] {
  const pending: Promise<unknown>[] = [];
  const sentFrom = new WeakMap<Request, string>();
  context.on('request', (r) => {
    if (r.resourceType() === 'prefetch' || /^(data|blob):/.test(r.url())) return;
    const page = pageOf(r);
    sentFrom.set(r, page);
    (tally[page] ??= { requests: 0, bytes: 0 }).requests += 1;
  });
  context.on('requestfinished', (r) => {
    const page = sentFrom.get(r);
    if (page === undefined) return;
    pending.push(
      bytesOf(r).then(
        (n) => {
          tally[page].bytes += n;
          note(resources, pathKey(r.url()), r.resourceType(), n);
        },
        () => undefined,
      ),
    );
  });
  return pending;
}

/** `base` with its pages' network recorded, when the step's counter set WORK_DIR. */
export function counted<T>(base: T): T {
  const dir = process.env.WORK_DIR;
  if (!dir) return base;
  const extend = (base as unknown as { extend(fixtures: object): unknown }).extend.bind(base);
  return extend({
    context: async ({ context }: { context: Context }, use: Use<Context>) => {
      const pending = watch(context);
      await use(context);
      await Promise.all(pending);
    },
    workNetwork: [
      async ({}, use: Use<void>, info: { workerIndex: number }) => {
        await use();
        if (!Object.keys(tally).length) return;
        mkdirSync(dir, { recursive: true });
        writeFileSync(`${dir}/net-${info.workerIndex}-${process.pid}.json`, `${JSON.stringify({ pages: tally, resources })}\n`);
      },
      { scope: 'worker', auto: true },
    ],
  }) as T;
}

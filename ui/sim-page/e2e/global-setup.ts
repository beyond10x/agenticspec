import { execFileSync } from 'node:child_process';
import { createReadStream, existsSync, mkdirSync, readFileSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { createServer } from 'node:http';
import path from 'node:path';
import type { AddressInfo } from 'node:net';
import { large, type Replay } from './replay.ts';

// Writes the pages under test into target/sim-page and serves that directory on a free port of
// 127.0.0.1 for the whole run, its address in SIM_PAGE_URL:
// - small/: `agenticspec sim run --events` of ui/sim-page/fixture (index.html, replay.json, ...);
// - plain/: the same run without --events, so without replay.json;
// - large/: the small page with the replay of a run of 94,473 events in place of its own.
const root = path.resolve(import.meta.dirname, '../../..');
const out = path.join(root, 'target/sim-page');
const types: Record<string, string> = {
  '.html': 'text/html; charset=utf-8',
  '.json': 'application/json',
};

const OPEN = '<script id="agenticspec-replay" type="application/json">';

function simRun(dir: string, events: boolean): void {
  const bin = path.join(root, 'target/debug/agenticspec');
  if (!existsSync(bin)) throw new Error(`${bin} is missing; build it first (task check:sim-page)`);
  const args = ['sim', 'run', path.join(root, 'ui/sim-page/fixture/experiment.yaml'), '--out', dir, '--threads', '2'];
  execFileSync(bin, events ? [...args, '--events'] : args, { stdio: ['ignore', 'ignore', 'inherit'] });
}

function writeLarge(): void {
  const html = readFileSync(path.join(out, 'small/index.html'), 'utf8');
  const small = JSON.parse(readFileSync(path.join(out, 'small/replay.json'), 'utf8')) as Replay;
  const text = JSON.stringify(large(small));
  const at = html.indexOf(OPEN);
  const close = html.indexOf('</script>', at);
  if (at < 0 || close < 0) throw new Error('small/index.html embeds no replay');
  const page = html.slice(0, at + OPEN.length) + text.replaceAll('<', '\\u003c') + html.slice(close);
  mkdirSync(path.join(out, 'large'), { recursive: true });
  writeFileSync(path.join(out, 'large/index.html'), page);
  writeFileSync(path.join(out, 'large/replay.json'), `${text}\n`);
}

export default async function globalSetup(): Promise<() => Promise<void>> {
  rmSync(out, { recursive: true, force: true });
  simRun(path.join(out, 'small'), true);
  simRun(path.join(out, 'plain'), false);
  writeLarge();
  const server = createServer((req, res) => {
    const rel = decodeURIComponent((req.url ?? '/').split('?')[0]).replace(/^\/+/, '');
    let file = path.resolve(out, rel);
    if (existsSync(file) && statSync(file).isDirectory()) file = path.join(file, 'index.html');
    if (!file.startsWith(out + path.sep) || !existsSync(file) || !statSync(file).isFile()) {
      res.writeHead(404).end();
      return;
    }
    res.writeHead(200, {
      'Content-Type': types[path.extname(file)] ?? 'application/octet-stream',
      'Content-Length': String(statSync(file).size),
    });
    createReadStream(file).pipe(res);
  });
  await new Promise<void>((resolve) => server.listen(0, '127.0.0.1', resolve));
  const { port } = server.address() as AddressInfo;
  process.env.SIM_PAGE_URL = `http://127.0.0.1:${port}/`;
  process.env.SIM_PAGE_DIR = out;
  return async () => {
    await new Promise<void>((resolve) => server.close(() => resolve()));
  };
}

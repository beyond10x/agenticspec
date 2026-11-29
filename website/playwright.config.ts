import {execFileSync} from 'node:child_process';
import {readFileSync} from 'node:fs';
import {defineConfig} from '@playwright/test';

// The fast loop of ux/site/adapter.json on the built site (website/build), served by
// `docusaurus serve` on a free port of 127.0.0.1: the gates (layout contract, axe-core, keyboard,
// the screen-only user, the page sweep), then the ratchet against ux/site/baseline.json.
// A test is killed at 60 s and the run at 120 s; the ten slowest tests are printed. One worker per
// CPU of the forge's runner (e2e/forge.json), here and on the forge; scripts/check-site.sh runs the
// gate on that many CPUs, so a host with more meets the 120 s at about the forge's speed when it is
// idle, and on a shared host holds the step to a CPU-time budget with a wider wall bound.
// A round (ux/site/round.sh, SITE_UX_ROUND set) runs the projects measure and report instead.

// The workers load this file again; the port is chosen once, in the runner, and passed on in the
// environment, so every worker reaches the same server.
if (!process.env.SITE_UX_PORT) {
  process.env.SITE_UX_PORT = execFileSync(process.execPath, [
    '-e',
    "const s=require('net').createServer();s.listen(0,'127.0.0.1',()=>{process.stdout.write(String(s.address().port));s.close()})",
  ])
    .toString()
    .trim();
}
const port = Number(process.env.SITE_UX_PORT);
// When the run started, set once in the runner like the port: an axe-core result older than this
// came from the cache of an earlier run (e2e/layout.ts, axeScans; S-05, T12).
if (!process.env.SITE_UX_STARTED) process.env.SITE_UX_STARTED = String(Date.now());
if (port === 8471 || port === 8472) throw new Error(`port ${port} serves the human; pick another SITE_UX_PORT`);
const origin = `http://127.0.0.1:${port}`;

// The bound of the whole run: 120 s for the gate (projects gates and ratchet); 14 min for a round,
// the projects measure and report, which play every task at five viewports and sweep every page,
// whether SITE_UX_ROUND is set or the project is named alone (S-02, T9). Each test is still killed
// at 60 s. The round is not given more: e2e/report.spec.ts fails it when the measure step takes
// more than 600 s (S-03 took 13.0 min, S-04 before its cheaper sweep 12.2 min; S-03, T1).
const projectArgs = process.argv.flatMap((a, i, all) => (a.startsWith('--project=') ? [a.slice(10)] : a === '--project' ? [all[i + 1] ?? ''] : []));
const round = !!process.env.SITE_UX_ROUND || projectArgs.some((p) => p === 'measure' || p === 'report');

export default defineConfig({
  testDir: 'e2e',
  timeout: 60_000,
  // SITE_UX_WALL_S: a wider wall bound for the gate on a shared host, where scripts/check-site.sh
  // holds the step to its CPU-time budget instead (e2e/forge.json); the runner keeps 120 s.
  globalTimeout: round ? 840_000 : Number(process.env.SITE_UX_WALL_S || 120) * 1000,
  fullyParallel: true,
  workers: JSON.parse(readFileSync(`${__dirname}/e2e/forge.json`, 'utf8')).cpus,
  forbidOnly: true,
  retries: 0,
  reporter: [['list'], ['./e2e/slowest.ts']],
  reportSlowTests: null,
  outputDir: '../target/site-ux/test-results',
  use: {browserName: 'chromium', headless: true, baseURL: `${origin}/agenticspec/`},
  webServer: {
    command: `npx docusaurus serve --dir build --host 127.0.0.1 --port ${port} --no-open`,
    url: `${origin}/agenticspec/`,
    reuseExistingServer: false,
    timeout: 30_000,
    stdout: 'ignore',
    stderr: 'pipe',
  },
  projects: [
    {name: 'gates', testMatch: /(gates|keyboard|pages|findings|graph)\.spec\.ts/},
    {name: 'ratchet', testMatch: /ratchet\.spec\.ts/, dependencies: ['gates']},
    {name: 'measure', testMatch: /measure\.spec\.ts/},
    {name: 'report', testMatch: /report\.spec\.ts/, dependencies: ['measure']},
  ],
});

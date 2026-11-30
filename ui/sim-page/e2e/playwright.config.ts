import { defineConfig } from '@playwright/test';

// The browser test of the page `agenticspec sim run --events` writes: the replay controls, the
// per-part counters and the links that carry at the time on the scrubber, against replay.json; the
// page without replay.json; and a run of 94,473 events played to its end at the highest speed. A
// test is killed at 60 s; on the forge the run at 120 s, locally scripts/work-count.sh bounds the
// work of the run and ends a hung one. The slowest tests are printed.
export default defineConfig({
  testDir: '.',
  testMatch: /.*\.spec\.ts/,
  timeout: 60_000,
  globalTimeout: process.env.GITHUB_ACTIONS === 'true' ? 120_000 : 0,
  fullyParallel: true,
  forbidOnly: true,
  retries: 0,
  reporter: [['list'], ['./slowest.ts']],
  outputDir: '../../../target/sim-page/test-results',
  globalSetup: './global-setup.ts',
  use: { browserName: 'chromium', headless: true },
});

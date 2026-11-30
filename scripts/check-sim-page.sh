#!/bin/sh
# The gate of the page `agenticspec sim run --events` writes: a build of the CLI, the types of the
# browser test in ui/sim-page, then the test itself (ui/sim-page/e2e): the replay controls, each
# part's counters and the links that carry at a time against replay.json, playing against
# scrubbing, the page without replay.json, a run of 94,473 events played to its end at the
# highest speed, and the page `sim run --live` serves, held after its first events, against the
# records it received. Playwright ends a test at 60 s and, on the forge, the run at 120 s; locally the
# work of the run is held against ux/work/sim-page.json (scripts/work-count.sh).
set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$root"
cargo build --quiet --locked -p agenticspec
cd ui
[ node_modules/.package-lock.json -nt package-lock.json ] || npm ci --no-audit --no-fund --loglevel=error
npx tsc --noEmit -p sim-page/tsconfig.json
npx playwright install --only-shell chromium >/dev/null
# Locally the step is bounded by its work, not its wall time (scripts/work-count.sh,
# ux/work/sim-page.json); on the forge Playwright ends it at 120 s.
sh ../scripts/work-count.sh sim-page ../ux/work/sim-page.json -- npx playwright test --config sim-page/e2e/playwright.config.ts --workers=2

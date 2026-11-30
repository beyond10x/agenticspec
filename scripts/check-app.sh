#!/bin/sh
# The gate of the hand-written app in ui/app: types (the app and the e2e suite), unit tests (L1),
# a build into target/ui/www, then the fast loop of the ui-iteration-loop (ux/adapter.json) on the fixtures: the layout
# contract, axe-core, the keyboard and the screen-only user (L2, L3), and the ratchet against
# ux/baseline.json and the findings rule. Playwright ends a test at 60 s and, on the forge, the run
# at 120 s; locally the work of the run is held against its baseline (scripts/work-count.sh).
set -eu
cd "$(dirname "$0")/../ui/app"
[ node_modules/.package-lock.json -nt package-lock.json ] || npm ci --no-audit --no-fund --loglevel=error
npx vue-tsc --noEmit
# The e2e suite and the round tools have a type check of their own (e2e/tsconfig.json): Playwright
# strips types and runs, so the app's check never saw them.
npx tsc --noEmit -p e2e/tsconfig.json
npx vitest run --maxWorkers=2
npx vite build --logLevel warn
npx playwright install --only-shell chromium >/dev/null
# Locally the step is bounded by its work, not its wall time (scripts/work-count.sh, the `work` key
# of ux/baseline.json); on the forge Playwright ends it at 120 s.
sh ../../scripts/work-count.sh app ../../ux/baseline.json -- npx playwright test --project=ratchet --workers=2

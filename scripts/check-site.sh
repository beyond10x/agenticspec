#!/bin/sh
# The gate of the docs site (website/): installs its dependencies and the browser when they are
# missing, builds the site into website/build only when its inputs changed or there is no build,
# then runs the fast loop of the ui-iteration-loop (ux/site/adapter.json) on the build, served by
# docusaurus serve on a free port: the layout contract, axe-core, the keyboard, the screen-only
# user, the page sweep (L2, L3) and the large-graph checks on the page of a 37-part fixture, then
# the ratchet against ux/site/baseline.json and the findings rule. Playwright ends a test at
# 60 s, with the forge runner's workers on as many CPUs (website/e2e/forge.json), for which the
# step holds as many slots of the pool. On the forge the run ends at 120 s of wall time; locally
# the step is bounded by its work instead (scripts/work-count.sh, the `work` key of the baseline).
#
# Builds and tests go through slot where the host has it (scripts/pool.sh); on the forge's runner
# they run as they are. The browser is the one of ui/app's Playwright (the same version, checked
# below), which the forge installs with its system libraries before the gate.
#
# Usage: sh scripts/check-site.sh [--build-only]
set -eu
cd "$(dirname "$0")/.."
. scripts/pool.sh
scratch=target/site-ux
stamp=$scratch/build.digest
mkdir -p "$scratch"

inputs() {
  find docs website \( -path website/build -o -path website/node_modules -o -path website/.docusaurus \
    -o -path website/e2e -o -path website/playwright.config.ts \) -prune -o -type f -print
}

digest=$(inputs | LC_ALL=C sort | while IFS= read -r f; do sha256sum "$f"; done | sha256sum | cut -d' ' -f1)

build=no
if [ ! -f website/build/sitemap.xml ]; then
  build="no build in website/build"
elif [ -f "$stamp" ]; then
  [ "$(cat "$stamp")" = "$digest" ] || build="its inputs changed since the last build"
else
  newer=$(inputs | while IFS= read -r f; do [ "$f" -nt website/build/sitemap.xml ] && echo "$f"; done | head -n 3)
  [ -z "$newer" ] || build="inputs newer than the build: $(echo "$newer" | tr '\n' ' ')"
fi

# One Playwright for the app and the site (the versions their lockfiles install), so one browser
# serves both gates.
version() { sed -n '/"node_modules\/@playwright\/test": {/,/}/s/.*"version": "\(.*\)".*/\1/p' "$1" | head -n 1; }
site_pw=$(version website/package-lock.json)
app_pw=$(version ui/app/package-lock.json)
if [ "$site_pw" != "$app_pw" ]; then
  echo "check-site: website has @playwright/test $site_pw, ui/app $app_pw; align them" >&2
  exit 1
fi

cd website
# node_modules is current when it was installed from this package-lock.json: its digest is kept in
# node_modules/.lock.sha256. A digest, not a file time: the forge restores node_modules from its
# cache with the times of the run that saved it, older than the checkout's package-lock.json.
lock=$(sha256sum < package-lock.json | cut -d' ' -f1)
if [ "$(cat node_modules/.lock.sha256 2>/dev/null)" != "$lock" ]; then
  npm ci --no-audit --no-fund --loglevel=error
  echo "$lock" > node_modules/.lock.sha256
fi
if [ "$build" != no ]; then
  echo "check-site: building the site: $build"
  started=$(date +%s)
  pool --timeout 15m npm run build
  echo "check-site: site built in $(($(date +%s) - started)) s"
else
  echo "check-site: the build in website/build is current"
fi
echo "$digest" > "../$stamp"
[ "${1:-}" = --build-only ] && exit 0

# The page of the 37-part fixture that e2e/graph.spec.ts opens, rendered by the simulator.
cargo build --quiet --locked -p agenticspec
../target/debug/agenticspec sim render ../crates/agenticspec-render/tests/fixtures/large-37.yaml --out "../$scratch/large-37.html" >/dev/null
# The render model page with collapsed regions that e2e/graph.spec.ts opens and closes.
../target/debug/agenticspec sim render ../crates/agenticspec-render/tests/fixtures/collapsed-regions.json --out "../$scratch/collapsed-regions.html" >/dev/null

npx playwright install --only-shell chromium >/dev/null

# The forge's runner has e2e/forge.json's CPUs, two threads of each core, and runs one Playwright
# worker per CPU (playwright.config.ts). A host with more CPUs runs the tests on as many threads of
# whole cores, the server and the browsers included, so its run takes about the forge's time and
# meets the same 120 s when the host is idle. 712f434 passed in 109 s on four separate cores of a
# build node and ran over 120 s on the forge and on two cores (four threads) of that node. On the
# forge the count is checked, so the number stays the runner's.
cpus=$(sed -n 's/^ *"cpus": *\([0-9][0-9]*\).*/\1/p' e2e/forge.json)
have=$(nproc)
if [ "${GITHUB_ACTIONS:-}" = true ] && [ "$have" != "$cpus" ]; then
  echo "check-site: the runner has $have CPUs, website/e2e/forge.json names $cpus; set it to $have" >&2
  exit 1
fi
# The threads of whole cores, core after core, until there are $cpus of them.
threads() {
  picked=
  n=0
  for d in /sys/devices/system/cpu/cpu[0-9]*; do
    [ "$n" -lt "$cpus" ] || break
    sib=$(cat "$d/topology/thread_siblings_list" 2>/dev/null) || continue
    for part in $(echo "$sib" | tr ',' ' '); do
      case $part in *-*) set -- $(seq "${part%-*}" "${part#*-}") ;; *) set -- "$part" ;; esac
      for c in "$@"; do
        case ",$picked," in *",$c,"*) continue ;; esac
        [ "$n" -lt "$cpus" ] || break
        picked=${picked:+$picked,}$c
        n=$((n + 1))
      done
    done
  done
  echo "$picked"
}
on=
[ "$have" -le "$cpus" ] || on="taskset -c $(threads)"
# A run starts with no axe-core results, as on the forge's fresh checkout; within the run each
# result is kept for the later tests (e2e/layout.ts, axeOnce).
rm -rf "../$scratch/axe"
# The step is a job of its own in the pool holding one slot per worker (scripts/pool.sh, reserve),
# also inside `slot task check`, so the pool does not start other jobs on the CPUs the workers use:
# de16166 went red at 44 % CPU pressure (35 passed in 120 s) while a nested `slot --tokens` held
# nothing. On the forge its 120 s of wall time is Playwright's bound. Locally the work counter runs
# inside the job, on the host that ran it: it counts the work of the step, holds it against the
# `work` key of ux/site/baseline.json, prints the wall time and the load average, and ends a hung
# step at its hang guard.
reserve "$cpus" sh ../scripts/work-count.sh site ../ux/site/baseline.json -- $on npx playwright test --project=ratchet
echo "check-site: ran on ${on:-all $have CPUs}"

#!/bin/sh
# The bound of a local browser step (check:site, check:app, check:studio, check:views): the work it
# does, not its wall time, which moves with the load of a shared host.
#
# Usage: sh scripts/work-count.sh <step> <baseline.json> -- <command>...
#
# On the forge (GITHUB_ACTIONS=true) it runs the command as it is: there each step keeps its 120 s
# of wall time, Playwright's globalTimeout. Elsewhere it runs the command under
# `perf stat -e instructions:u`, which counts the instructions retired in user space by the command
# and every process it starts (the runner, its server, the browsers), into target/work/<step>/perf.csv;
# the tests write the requests and bytes of every page they open beside it (ui/app/e2e/network.ts,
# WORK_DIR). Then ui/app/e2e/work.ts holds the counts against the `work` key of <baseline.json>:
# a count worse than the baseline beyond its tolerance fails the step, and so does a better one
# until WORK_RATCHET=write takes it into the baseline in the same change. A host without a counter
# of retired instructions (no perf, or a virtual machine without one) holds the network only and
# says so. A hang guard ends the command after WORK_HANG_S seconds of wall time (480 by default).
set -eu
step=$1
baseline=$2
shift 2
[ "${1:-}" = -- ] && shift

if [ "${GITHUB_ACTIONS:-}" = true ]; then
  exec "$@"
fi

root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
case $baseline in /*) ;; *) baseline=$PWD/$baseline ;; esac
dir=$root/target/work/$step
rm -rf "$dir"
mkdir -p "$dir"
export WORK_DIR="$dir"
hang=${WORK_HANG_S:-480}

counter=none
if command -v perf >/dev/null 2>&1 &&
  perf stat -e instructions:u -x, -o "$dir/probe.csv" -- true 2>/dev/null &&
  grep -q '^[0-9][0-9]*,' "$dir/probe.csv"; then
  counter=perf
fi
rm -f "$dir/probe.csv"

echo "work: $step: load average $(cut -d' ' -f1-3 /proc/loadavg) on $(nproc) CPUs at the start"
started=$(date +%s)
status=0
if [ "$counter" = perf ]; then
  perf stat -e instructions:u -x, -o "$dir/perf.csv" -- timeout -k 15 "$hang" "$@" || status=$?
else
  timeout -k 15 "$hang" "$@" || status=$?
fi
echo "work: $step: $(($(date +%s) - started)) s of wall time, load average $(cut -d' ' -f1-3 /proc/loadavg) at the end"
if [ "$status" = 124 ] || [ "$status" = 137 ]; then
  echo "work: $step: ended by the hang guard after $hang s of wall time" >&2
fi
[ "$status" = 0 ] || exit "$status"
node "$root/ui/app/e2e/work.ts" "$step" "$baseline" "$dir"

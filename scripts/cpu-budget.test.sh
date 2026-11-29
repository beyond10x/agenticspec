#!/bin/sh
# Cases of scripts/cpu-budget.sh: a command under its CPU budget passes, one over it fails, a
# failing command keeps its status, and the time of a grandchild counts. `task check:scripts`
# runs it; it burns about 2 s of CPU.
set -eu

here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
fail=0

# A loop that burns about one second of CPU time in a child of a child.
burn='sh -c "i=0; while [ \$i -lt 300000 ]; do i=\$((i + 1)); done"'

# case_ <expected status> <budget> <command>
case_() {
  want=$1
  budget=$2
  cmd=$3
  set +e
  out=$(sh "$here/cpu-budget.sh" "$budget" sh -c "$cmd" 2>&1)
  got=$?
  set -e
  if [ "$got" != "$want" ]; then
    echo "cpu-budget: [$cmd] with budget $budget exited $got, expected $want: $out" >&2
    fail=1
  fi
}

case_ 0 30 "true"
case_ 0 30 "$burn"
case_ 1 0 "$burn"
case_ 3 30 "exit 3"

[ "$fail" -eq 0 ] && echo "cpu-budget.test: 4 cases passed"
exit "$fail"

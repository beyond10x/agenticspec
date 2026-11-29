#!/bin/sh
# cpu-budget.sh BUDGET_S CMD...: runs CMD and fails when it fails or when CMD and every process
# under it used more than BUDGET_S seconds of CPU time (user and system). The local site gate
# (scripts/check-site.sh) runs its Playwright step this way: CPU time is the step's cost and does
# not grow with the load of a shared host, where its wall time does. The forge's runner keeps the
# wall-time bound of playwright.config.ts.
#
# Where the host has a systemd user manager, CMD runs in a transient scope and the CPU time is the
# scope's cgroup's (cpu.stat usage_usec): every process counts, also one its parent never waited
# for, such as the processes of a browser. Elsewhere it is what `times` reports for the children
# this shell waited for, which leaves such processes out; the line printed says which.
#
# Prints one line: `cpu-budget: <n> s of CPU time (<how>), budget <BUDGET_S> s`.
# Exit: CMD's status when it failed; 1 when it passed over the budget; 0 otherwise.
set -u
budget=${1:?usage: cpu-budget.sh BUDGET_S CMD...}
shift
[ $# -gt 0 ] || { echo "usage: cpu-budget.sh BUDGET_S CMD..." >&2; exit 2; }

if [ -z "${CPU_BUDGET_SCOPE:-}" ] && command -v systemd-run > /dev/null 2>&1 &&
  systemd-run --user --scope --quiet true > /dev/null 2>&1; then
  unit=cpu-budget-$$-$(date +%s)
  exec env CPU_BUDGET_SCOPE="$unit.scope" systemd-run --user --scope --quiet --unit="$unit" sh "$0" "$budget" "$@"
fi

"$@"
status=$?

cg=
# Only the scope started above: its cgroup ends with the unit's name.
if [ -n "${CPU_BUDGET_SCOPE:-}" ]; then
  cg=$(sed -n 's/^0:://p' /proc/self/cgroup)
  case $cg in */"$CPU_BUDGET_SCOPE") ;; *) cg= ;; esac
fi
if [ -n "$cg" ] && [ -r "/sys/fs/cgroup$cg/cpu.stat" ]; then
  usec=$(sed -n 's/^usage_usec //p' "/sys/fs/cgroup$cg/cpu.stat")
  used=$(((usec + 500000) / 1000000))
  how="every process of its scope"
else
  # The second line of `times`: the user and system time of the children this shell waited for,
  # each as <minutes>m<seconds>s. `times` runs in this shell, not in a command substitution (a
  # subshell has no children), into a file under target/.
  mkdir -p "$(dirname "$0")/../target"
  rec="$(dirname "$0")/../target/cpu-budget.$$"
  times > "$rec"
  used=$(sed -n 2p "$rec" | awk '{
    t = 0
    for (i = 1; i <= 2; i++) { split($i, p, "m"); sub("s", "", p[2]); t += p[1] * 60 + p[2] }
    printf "%d", t + 0.5
  }')
  rm -f "$rec"
  how="the processes it waited for"
fi
echo "cpu-budget: $used s of CPU time ($how), budget $budget s"
over=0
if [ "$used" -gt "$budget" ]; then
  echo "cpu-budget: over the budget by $((used - budget)) s: make the step cheaper, do not raise the budget" >&2
  over=1
fi
[ "$status" -eq 0 ] || exit "$status"
exit "$over"

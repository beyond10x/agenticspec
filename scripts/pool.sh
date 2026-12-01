# Sourced by the scripts that build or test (scripts/check-site.sh, ux/site/round.sh).
# pool [--here] [--local] [--timeout D] [--tokens N] CMD...: runs CMD through slot, the shared build pool of the
# workstation, when the host has it; the forge's runner has none, so there CMD runs as it is, the
# pool's flags dropped.
pool() {
  if command -v slot >/dev/null 2>&1; then
    slot "$@"
    return
  fi
  while [ $# -gt 0 ]; do
    case $1 in
      --here | --local) shift ;;
      --timeout | --tokens) shift 2 ;;
      --timeout=* | --tokens=*) shift ;;
      *) break ;;
    esac
  done
  "$@"
}

# reserve N CMD...: runs CMD as a job of its own that holds N slots of the pool, also inside a slot
# job (`slot task check`). There a plain `slot --tokens N` runs CMD on the outer job's slots and
# holds nothing more (SLOT_JOB is set), so the pool would start other jobs on the CPUs CMD uses.
# Without slot (the forge's runner) CMD runs as it is.
reserve() {
  n=$1
  shift
  if command -v slot >/dev/null 2>&1; then
    env -u SLOT_JOB -u SLOT_WIDTH slot --here --tokens "$n" "$@"
    return
  fi
  "$@"
}

#!/bin/sh
# Cases of scripts/pool.sh: through slot when the host has it, the command alone (the pool's flags
# dropped) when it has not, as on the forge's runner; `reserve` as a job of its own also inside a slot
# job. `task check:scripts` runs it.
set -eu

here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
fail=0

# A fake slot on PATH that prints what it was given.
mkdir -p "$here/../target"
bin=$(mktemp -d "$here/../target/pool-test.XXXXXX")
trap 'rm -rf "$bin"' EXIT
printf '#!/bin/sh\necho "slot $*${SLOT_JOB:+ inside job $SLOT_JOB}"\n' > "$bin/slot"
chmod +x "$bin/slot"
nobin="$bin/none"
mkdir -p "$nobin"

# case_ <PATH> <expected output> <pool arguments>...
case_() {
  path=$1
  want=$2
  shift 2
  got=$(PATH="$path" env -u SLOT_JOB sh -c '. "$1"; shift; pool "$@"' sh "$here/pool.sh" "$@")
  if [ "$got" != "$want" ]; then
    echo "pool: [$*] with PATH=$path gave \"$got\", expected \"$want\"" >&2
    fail=1
  fi
}

case_ "$bin:/usr/bin:/bin" "slot --here --timeout 15m echo a" --here --timeout 15m echo a
case_ "$nobin:/usr/bin:/bin" "a" --here --timeout 15m echo a
case_ "$nobin:/usr/bin:/bin" "a b" --timeout=2m --local echo a b
case_ "$nobin:/usr/bin:/bin" "--x" echo --x
case_ "$bin:/usr/bin:/bin" "slot --tokens 4 echo a" --tokens 4 echo a
case_ "$nobin:/usr/bin:/bin" "a" --tokens 4 echo a
case_ "$nobin:/usr/bin:/bin" "a" --tokens=4 echo a

# Inside a slot job (SLOT_JOB set) a nested `slot --tokens` holds nothing more; reserve submits a
# job of its own on this host (--here: the work counter holds a baseline of this host, and the
# browsers and the built site are here), so the fake slot sees no SLOT_JOB.
reserve_() {
  path=$1
  want=$2
  shift 2
  got=$(PATH="$path" SLOT_JOB=7 sh -c '. "$1"; shift; reserve "$@"' sh "$here/pool.sh" "$@" 2>&1) || true
  if [ "$got" != "$want" ]; then
    echo "reserve: [$*] with PATH=$path gave \"$got\", expected \"$want\"" >&2
    fail=1
  fi
}

reserve_ "$bin:/usr/bin:/bin" "slot --here --tokens 4 echo a" 4 echo a
reserve_ "$nobin:/usr/bin:/bin" "a" 4 echo a

if [ "$fail" -ne 0 ]; then exit 1; fi
echo "pool: 9 cases pass"

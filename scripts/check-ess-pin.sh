#!/bin/sh
# Hold every `requires: ess` of the repository to the one release the workflows install. The
# workflows (.github/workflows/*.yml) each set ESS_VERSION and must agree; every ess-inputs.yaml
# that has a `requires: ess` line must name exactly that version (no range), and the root
# ess-inputs.yaml must have one, so an `ess` run at the root is the release CI runs. A release a
# workflow names literally (`ess-<version>`, as in a cache key) and the release AGENTS.md names as
# pinned are that release too.
# Usage: scripts/check-ess-pin.sh [root]   (root defaults to the repository)
set -eu

root=${1:-$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)}
cd "$root"
fail=0

versions=$(grep -h 'ESS_VERSION: ' .github/workflows/*.yml 2>/dev/null | sed 's/.*ESS_VERSION: *"\{0,1\}\([^" ]*\)"\{0,1\}.*/\1/' | sort -u)
count=$(printf '%s\n' "$versions" | grep -c . || true)
if [ "$count" -ne 1 ]; then
  echo "check-ess-pin: the workflows name $count ESS_VERSION values, expected exactly one: $(echo $versions)" >&2
  exit 1
fi
ci=$versions

# A release a workflow names literally (a cache key `...-ess-<version>-...`) is that one too.
for lit in $(grep -ohE 'ess-[0-9]+\.[0-9]+\.[0-9]+' .github/workflows/*.yml 2>/dev/null | sort -u); do
  if [ "$lit" != "ess-$ci" ]; then
    echo "check-ess-pin: a workflow names $lit, CI installs ess $ci" >&2
    fail=1
  fi
done

# AGENTS.md, where there is one, names the pinned release on its "One ESS release is pinned" line.
if [ -f AGENTS.md ]; then
  line=$(grep '^- One ESS release is pinned:' AGENTS.md || true)
  named=$(printf '%s\n' "$line" | grep -oE '`[0-9]+\.[0-9]+\.[0-9]+`' | tr -d '`' | sort -u)
  if [ -z "$line" ]; then
    echo "check-ess-pin: AGENTS.md has no line '- One ESS release is pinned: ...'" >&2
    fail=1
  elif [ "$named" != "$ci" ]; then
    echo "check-ess-pin: AGENTS.md names ess $(echo $named) as pinned, CI installs ess $ci" >&2
    fail=1
  fi
fi

if ! grep -q '^requires: ess ' ess-inputs.yaml 2>/dev/null; then
  echo "check-ess-pin: ess-inputs.yaml at the root has no 'requires: ess' line" >&2
  fail=1
fi

files=$(find . \( -name target -o -name node_modules -o -name .git -o -name build \) -prune -o -name ess-inputs.yaml -print | sort)
n=0
for f in $files; do
  line=$(grep '^requires: ess' "$f" || true)
  [ -n "$line" ] || continue
  n=$((n + 1))
  if [ "$line" != "requires: ess $ci" ]; then
    echo "check-ess-pin: $f has '$line', CI installs ess $ci" >&2
    fail=1
  fi
done

if [ "$fail" -ne 0 ]; then
  exit 1
fi
echo "check-ess-pin: $n ess-inputs.yaml file(s) require ess $ci, as CI installs"

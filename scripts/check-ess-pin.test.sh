#!/bin/sh
# Cases of scripts/check-ess-pin.sh on small trees, and the repository itself.
# `task check:scripts` runs it.
set -eu

here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
fail=0

mkdir -p "$here/../target"
tmp=$(mktemp -d "$here/../target/ess-pin-test.XXXXXX")
trap 'rm -rf "$tmp"' EXIT

# tree_ <name> <workflow version> <root requires line> <sub requires line>
tree_() {
  d="$tmp/$1"
  mkdir -p "$d/.github/workflows" "$d/sub"
  printf 'env:\n  ESS_VERSION: "%s"\n' "$2" > "$d/.github/workflows/a.yml"
  printf 'format: ess-inputs/2\n%s\n' "$3" > "$d/ess-inputs.yaml"
  printf 'format: ess-inputs/2\n%s\n' "$4" > "$d/sub/ess-inputs.yaml"
}

# case_ <name> <expected exit 0|1>
case_() {
  if sh "$here/check-ess-pin.sh" "$tmp/$1" > "$tmp/$1.out" 2>&1; then got=0; else got=1; fi
  if [ "$got" != "$2" ]; then
    echo "check-ess-pin: case $1 exited $got, expected $2" >&2
    cat "$tmp/$1.out" >&2
    fail=1
  fi
}

tree_ same 0.99.2 'requires: ess 0.99.2' 'requires: ess 0.99.2'
case_ same 0

tree_ range 0.99.2 'requires: ess 0.99' 'requires: ess 0.99.2'
case_ range 1

tree_ sub-differs 0.99.2 'requires: ess 0.99.2' 'requires: ess 0.99.14'
case_ sub-differs 1

tree_ ci-moved 0.99.14 'requires: ess 0.99.2' 'requires: ess 0.99.2'
case_ ci-moved 1

tree_ no-root-pin 0.99.2 'specification: []' 'requires: ess 0.99.2'
case_ no-root-pin 1

tree_ two-versions 0.99.2 'requires: ess 0.99.2' 'requires: ess 0.99.2'
printf 'env:\n  ESS_VERSION: "0.99.14"\n' > "$tmp/two-versions/.github/workflows/b.yml"
case_ two-versions 1

# A workflow that names a release literally (a cache key) names the one ESS_VERSION.
tree_ literal-same 0.99.17 'requires: ess 0.99.17' 'requires: ess 0.99.17'
printf '    key: blocks-conform-ess-0.99.17-x\n' >> "$tmp/literal-same/.github/workflows/a.yml"
case_ literal-same 0

tree_ literal-differs 0.99.17 'requires: ess 0.99.17' 'requires: ess 0.99.17'
printf '    key: blocks-conform-ess-0.99.2-x\n' >> "$tmp/literal-differs/.github/workflows/a.yml"
case_ literal-differs 1

# AGENTS.md names the pinned release on its "One ESS release is pinned" line.
tree_ agents-same 0.99.17 'requires: ess 0.99.17' 'requires: ess 0.99.17'
printf -- '- One ESS release is pinned: `ESS_VERSION` of the workflows, `0.99.17`.\n' > "$tmp/agents-same/AGENTS.md"
case_ agents-same 0

tree_ agents-differs 0.99.17 'requires: ess 0.99.17' 'requires: ess 0.99.17'
printf -- '- One ESS release is pinned: `ESS_VERSION` of the workflows, `0.99.2`.\n' > "$tmp/agents-differs/AGENTS.md"
case_ agents-differs 1

tree_ agents-no-line 0.99.17 'requires: ess 0.99.17' 'requires: ess 0.99.17'
printf -- '# Rules\n' > "$tmp/agents-no-line/AGENTS.md"
case_ agents-no-line 1

# The repository itself.
if ! sh "$here/check-ess-pin.sh" > "$tmp/repo.out" 2>&1; then
  echo "check-ess-pin: the repository does not hold:" >&2
  cat "$tmp/repo.out" >&2
  fail=1
fi

exit "$fail"

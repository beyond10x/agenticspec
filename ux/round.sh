#!/bin/sh
# The Measure step of a ui-iteration-loop round: builds the app, plays every scenario at every
# viewport of ux/adapter.json in both themes on the fixtures (and the B of an open design decision),
# and writes ux/rounds/<round>/ (report.md, round.json, raw/, shots/) and a row of
# ux/rounds/trend.md. The review agents and the triage follow by hand.
# Usage: sh ux/round.sh R-nn [after]
#   after: the measure after the round's change set; writes report-after.md, round-after.json,
#   raw-after/ and shots-after/ beside the first measure, and the round's trend row.
# The raw run files and every frame stay in target/ux/measure/R-nn[-after]/; a later round does
# not touch them.
set -eu
round=${1:?usage: sh ux/round.sh R-nn [after]}
phase=${2:-}
case $round in R-[0-9][0-9]) ;; *) echo "round.sh: $round is not R-nn" >&2; exit 2 ;; esac
case $phase in '' | after) ;; *) echo "round.sh: $phase is not after" >&2; exit 2 ;; esac
tag=$round${phase:+-$phase}
cd "$(dirname "$0")/.."
# The state the round measures, taken before the build (T32 of R-06): the commit and the uncommitted
# files of the app, the tools and the cards. The report reads it, not the worktree after the measure.
mkdir -p target/ux/measure
{ git rev-parse --short HEAD; git status --porcelain -- ui ux ':!ux/rounds' ':!ux/findings'; } > "target/ux/measure/$tag.state"
sh scripts/ui-build.sh
rm -rf "target/ux/measure/$tag"
cd ui/app
UX_ROUND=$round UX_PHASE=$phase slot --local --timeout 20m npx playwright test --project=report --workers=2
echo "round.sh: ux/rounds/$round/report${phase:+-$phase}.md"

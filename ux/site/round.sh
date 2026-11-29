#!/bin/sh
# The Measure step of a ui-iteration-loop round of the docs site: builds the site when its inputs
# changed, plays every docs task at every viewport of ux/site/adapter.json in both themes, sweeps
# every page of the sitemap, and writes ux/site/rounds/<round>/ (report.md, round.json, raw/ with
# every run file, shots/) and a row of ux/site/rounds/trend.md. The review agents and the triage
# follow by hand. With "after": the measurement after the change set, into report-after.md,
# round-after.json, raw-after/ and shots-after/, and the round's trend row.
# Through slot where the host has it (scripts/pool.sh); the build node returns the files under ux/
# but not target/site-ux/measure, so the report copies the run files into raw/ (S-05).
# Usage: sh ux/site/round.sh S-nn [after]
set -eu
round=${1:?usage: sh ux/site/round.sh S-nn [after]}
after=
if [ "${2:-}" = after ]; then after=1; elif [ -n "${2:-}" ]; then echo "round.sh: $2 is not after" >&2; exit 2; fi
case $round in S-[0-9][0-9]) ;; *) echo "round.sh: $round is not S-nn" >&2; exit 2 ;; esac
cd "$(dirname "$0")/../.."
. scripts/pool.sh
sh scripts/check-site.sh --build-only
rm -rf target/site-ux/measure
cd website
npx playwright install --only-shell chromium >/dev/null
SITE_UX_ROUND=$round SITE_UX_AFTER=$after pool --timeout 15m npx playwright test --project=report --workers=4
echo "round.sh: ux/site/rounds/$round/report${after:+-after}.md"

---
format: aep.planning-md/3
id: story:site-gate-budget
kind: story
status: active
title: check:site ends within the 120 s step budget on the forge
relations:
- decomposes: epic:docs-site
scope:
- confidence: cited
  path: .github/workflows/pages.yml
- confidence: cited
  path: CHANGELOG.md
- confidence: cited
  path: scripts/check-site.sh
revision: 6
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T22:41:42Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T22:41:42Z", actor: "human:operator", revision: 3}
---
## Problem

The `check:site` step of the gate ran over the 120 s step budget on the forge: 144 s on `main`
658f9d7 (run 46315498387, rerun job 141518097293) and 146 s on PR 64. Of the 144 s, `npm ci` of
`website/` took 28 s and the site build 13 s; the gates and the ratchet took 101 s of wall time,
inside their own 120 s bound. The gate job has neither `website/node_modules` nor `website/build`,
so every run installs and builds, though the job `build` of the same workflow builds the site too.
A step over the budget is a defect, fixed before the next feature.

## Outcome

The gate restores `website/node_modules` from the forge's cache keyed by
`website/package-lock.json`, and `website/build` with `target/site-ux/build.digest` keyed by
`docs/` and `website/`. `scripts/check-site.sh` reinstalls only when the digest of the lockfile
differs from `website/node_modules/.lock.sha256`: a restored cache keeps the file times of the run
that saved it, so the comparison of times it made before would install again.

## Acceptance

On the forge, a gate run over sources whose docs and lockfile match a saved cache prints
`check-site: the build in website/build is current`, runs no `npm ci` for `website/`, and
`check:site` takes under 120 s.

## Scope

- `.github/workflows/pages.yml`: two cache steps.
- `scripts/check-site.sh`: the lockfile digest.
- `CHANGELOG.md`.

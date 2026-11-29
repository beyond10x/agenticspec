---
format: aep.planning-md/3
id: story:browser-gates-work-count
kind: story
status: active
title: The local app, studio and views gates count work instead of timing it
relations:
- decomposes: epic:view-layer
- depends_on: story:site-gate-work-count
scope:
- confidence: cited
  path: CHANGELOG.md
- confidence: cited
  path: scripts/check-app.sh
- confidence: cited
  path: scripts/check-studio.sh
- confidence: cited
  path: scripts/check-views.sh
- confidence: cited
  path: ui
- confidence: cited
  path: ux
revision: 9
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T23:56:45Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T23:56:45Z", actor: "human:operator", revision: 3}
---
## Problem

The other browser steps of the local gate are bounded by wall time like `check:site` was:
`check:app` failed on its Playwright run's 120 s bound with 90 of 98 tests passed at load average
16-21 on the shared build host (gate of integration/2026-11-29-j, 2026-11-30) and passed on a
rerun. A rerun is not a fix. `check:studio` and `check:views` run Playwright the same way.

## Outcome

Locally, `check:app`, `check:studio` and `check:views` are bounded the way the owner chose for
`check:site` (story:site-gate-work-count, option C): the instructions retired by every process of
the step and the network bytes and requests per page, ratcheted against each step's baseline with
a tolerance, plus a hang guard at a fixed wall time. One counter script serves all four steps. The
forge keeps each step's 120 s wall budget.

## Acceptance

For each of the three steps, two runs on one tree, one on an idle host and one under load, give
counts within the tolerance of each other while their wall times differ; a change that adds a
page's worth of script fails the step's ratchet; no test over 60 s.

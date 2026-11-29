---
format: aep.planning-md/3
id: story:site-gate-work-count
kind: story
status: active
title: The local site gate counts the work of its step instead of timing it
relations:
- decomposes: epic:docs-site
scope:
- confidence: cited
  path: AGENTS.md
- confidence: cited
  path: CHANGELOG.md
- confidence: cited
  path: scripts/check-site.sh
- confidence: cited
  path: ux/site
- confidence: cited
  path: website/e2e
revision: 8
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T23:24:41Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T23:24:41Z", actor: "human:operator", revision: 3}
---
## Problem

The local `check:site` step is held to 120 s of wall time like the forge's runner. On the shared
build host the same change set takes 102-132 s of wall time and 338-342 s of CPU time depending on
the host's load, so the step fails on changes that touched no site file, and a rerun with its load
figure is the interim rule. A CPU-time budget (round S-06) narrows the spread but still moves with
the load. Decision of the owner, 2026-11-30: option C, count the work. Related:
story:site-gate-budget (the forge's step under 120 s).

## Outcome

Locally, `scripts/check-site.sh` measures the instructions retired by every process of the
Playwright step (the server, the browser and Node), with `perf stat` counting the step's process
tree, and the network bytes and requests per page that Playwright sees. The counts are written per
page and for the step into the round directory and ratcheted against `ux/site/baseline.json` with a
tolerance: a change that adds work beyond it fails, an improvement is taken into the baseline in the
same change. A hang guard ends the step at a fixed wall time. The forge keeps its 120 s wall budget.
The CPU-time budget of round S-06 is not merged.

## Acceptance

Two runs of the step on one tree, one on an idle host and one under load, give instruction counts
within the tolerance of each other while their wall times differ; a change that adds a page's
worth of script fails the ratchet; the test of the counter runs under 60 s.

---
format: aep.planning-md/3
id: story:module-requirements
kind: story
status: implemented
title: A requirement on a nested module reads the sum over its parts
relations:
- decomposes: epic:simulator-and-search
- informed_by: story:architecture-references
- informed_by: story:requirements-kpis
scope:
- confidence: cited
  path: CHANGELOG.md
- confidence: inferred
  path: crates/agenticspec-sim/src/nest.rs
- confidence: cited
  path: crates/agenticspec-sim/src/requirements.rs
- confidence: inferred
  path: crates/agenticspec-sim/src/search.rs
- confidence: cited
  path: crates/agenticspec-sim/tests
- confidence: inferred
  path: kpis/catalogue.yaml
revision: 14
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T23:22:43Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-30T01:23:52Z", actor: "human:operator", revision: 11}
- {from: "active", to: "implemented", at: "2026-11-30T06:10:52Z", actor: "human:operator", revision: 14, decided_on: {"recorded":{"test_result":1}}}
---
## Problem

R162 (an adopter modelling an operations setup, read against main 658f9d7; its Q3, N9): a requirement names one part (`work.workers`); a requirement on a part
inside a module (`work.verifier`) refuses every variant without that part. A cap on a module's
spend as a whole, such as `cost_usd <= 150`, cannot be written.

## Outcome

A requirement whose `part:` names an architecture part (a nested module) reads the sum of its
flattened parts' KPI values where the KPI is additive, and refuses a non-additive KPI there with a
named reason. Every entry of `kpis/counts.yaml` is a count and so additive; an entry of
`kpis/catalogue.yaml` is additive when it is marked so (a count or a sum, `cost_usd`,
`tasks_done`); a rate, a ratio or a percentile is not. `kpis/counts.yaml` is read, not edited. The requirement
key is K12 (story:requirements-kpis, epic:architecture-deployment); this story sits under
epic:simulator-and-search because the search (`search.rs`) is what reads requirements over
variants.

## Acceptance

1. With a verifier: a requirement `cost_usd <= 150` on the module part `work` is evaluated on the
   variant with a verifier; its value equals the sum of the `cost_usd` of the module's flattened
   parts in that variant's `result.json`, each call counted once: for a KPI the simulator books on
   both the caller and the model or gateway (`cost_usd`, `rate_limited_seconds`), parts of block model and
   gateway are left out of the sum.
2. Without a verifier: the same requirement is evaluated (not refused) on the variant without a
   verifier; its value equals the same sum for that variant.
3. Refusal: a requirement on the module part with a non-additive KPI (`queue_wait_p50_seconds`) is refused
   by `sim check` with `requirement_invalid` naming the KPI and the reason "not additive".
4. Bytes: every committed `result.json` keeps its bytes.

Each test under 5 s; builds and tests through `slot` on the build node.

## Scope

- `crates/agenticspec-sim/src/requirements.rs` (`value_in`), `search.rs`, `nest.rs` (the nested
  entries hold the flattened parts; one shared helper, also for story:bundle-module-external).
- `kpis/catalogue.yaml` (marking additive KPIs), `crates/agenticspec-sim/tests`, `CHANGELOG.md`.

---
format: aep.planning-md/3
id: story:route-needs-and-model-rank
kind: story
status: proposed
title: Self-hosted billing, a process's route need, model ranks and a model policy per task kind
relations:
- decomposes: epic:building-blocks
- informed_by: story:block-remainders
- informed_by: story:sim-model-billing
scope:
- confidence: cited
  path: blocks/2-intelligence/model.yaml
- confidence: cited
  path: blocks/4-agent/harness.yaml
- confidence: cited
  path: blocks/5-work/process.yaml
- confidence: cited
  path: blocks/scenarios/harness
- confidence: cited
  path: blocks/settings.yaml
- confidence: cited
  path: crates/agenticspec-sim/src/settings.rs
- confidence: cited
  path: crates/agenticspec-sim/tests
revision: 3
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T23:00:40Z", actor: "human:operator", revision: 2}
---
## Problem

R148 (adopter's R13, G6, G11): an adopter modelling an operations setup, read against main
658f9d7. A route states its auth kind and billing (including self-hosted); a process states which
route it needs or that it needs none; a session has a model policy with a ceiling that refuses a
model above it. Example: sub-agents default to a mid model, code work uses the top allowed model,
nothing above it; a run whose programs all have budget 0 takes no route.

- The model block has no auth or billing on a route.
- The model part's `billing` has no self-hosted (`blocks/settings.yaml:56`).
- `requested_route` is unchecked (`blocks/4-agent/harness.yaml:148`).

`story:block-remainders` M23 takes a route's auth and billing kinds and M27 a model policy with a
ceiling; `story:sim-model-billing` reads `billing` in the simulator. This story adds self-hosted
billing, a process's route need, model ranks and the per-task-kind policy.

## Outcome

- `Route.auth [Client, Bearer, Anonymous]`, `Route.billing [Subscription, Metered, SelfHosted,
  None]`; the model part's `billing` setting gains `self_hosted`, priced as not metered.
- `ProcessRoute (process, route, needs_model)`.
- `ModelRank (model, rank)`; `ModelPolicy` (default, per task kind, ceiling as a rank) on a
  session.
- `OpenSession` and `SpawnSession` refuse a requested route above the ceiling (`AboveCeiling`).

## Acceptance

- Scenario `above-ceiling`: ceiling rank 2; a spawn requesting rank 3: refused `AboveCeiling`; rank
  2: spawned.
- `sim check` accepts `billing: self_hosted` on a model part.
- `ess specify validate --path blocks --strict-requires` and `task check:blocks` pass; tests through
  `slot`, no test over 60 s, the test step within 120 s.

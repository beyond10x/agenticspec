---
format: aep.planning-md/3
id: story:sim-model-part-price
kind: story
status: proposed
title: The simulator prices a call by its model part's price
relations:
- decomposes: epic:simulator-and-search
- depends_on: story:sim-model-billing
scope:
- confidence: cited
  path: CHANGELOG.md
- confidence: cited
  path: blocks/settings.yaml
- confidence: cited
  path: crates/agenticspec-sim/src/settings.rs
- confidence: cited
  path: crates/agenticspec-sim/src/sim.rs
- confidence: cited
  path: crates/agenticspec-sim/tests
revision: 3
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T23:00:43Z", actor: "human:operator", revision: 2}
---
## Problem

R156 (adopter's R21, G22): an adopter modelling an operations setup, read against main 658f9d7.
Two models on one route cost what each model's part states. Example: route R serves a cheap and an
expensive model. The simulator prices by route: `profile.prices.get(route)`
(`crates/agenticspec-sim/src/sim.rs:574`).

`story:sim-model-billing` prices a call per token only for a metered model, in the same code; this
story comes after it.

## Outcome

- A model part setting `price`, read as `agentic.model.TokenPrice`.
- The profile's route price applies only when the part states none.

## Acceptance

- Two model parts on one route with prices 1 and 10 per unit and equal shares: cost ratio 1:10 in
  `result.json`.
- Every committed `result.json` without the setting is unchanged. Each test under 5 s; builds and
  tests through `slot`, no test over 60 s, the test step within 120 s.

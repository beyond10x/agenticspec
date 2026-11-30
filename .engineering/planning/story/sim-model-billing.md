---
format: aep.planning-md/3
id: story:sim-model-billing
kind: story
status: implemented
title: The simulator prices a call per token only for a metered model
relations:
- decomposes: epic:simulator-and-search
scope:
- confidence: cited
  path: CHANGELOG.md
- confidence: cited
  path: crates/agenticspec-sim/src
- confidence: cited
  path: crates/agenticspec-sim/tests
revision: 7
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T22:53:00Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T22:53:00Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-30T06:10:51Z", actor: "human:operator", revision: 7, decided_on: {"recorded":{"test_result":1}}}
---
## Problem

R134 (an adopter designing an architecture on main 658f9d7): the setting `billing` of a model
part (`blocks/settings.yaml`: `subscription`, `metered`, `none`; default `metered`) is validated but
the simulator does not read it. A route to a model on a subscription is priced per token, so the
simulated cost of an architecture that runs on subscriptions is wrong.

## Outcome

The simulator prices a call per token only when its model's `billing` is `metered`. With
`subscription` or `none` a call adds no cost per token; its tokens are still counted, and
`result.json` names each model's billing beside its cost. Architectures without the setting keep
their `result.json` byte for byte.

## Acceptance

A test architecture with one metered and one subscription model: the cost counts only the metered
model's tokens; the subscription model's tokens are reported with cost 0. Every committed
`result.json` is unchanged. Each test under 5 s; builds and tests through `slot`.

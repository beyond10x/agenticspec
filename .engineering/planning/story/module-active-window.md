---
format: aep.planning-md/3
id: story:module-active-window
kind: story
status: implemented
title: A nested module can be off for a window of the run and hands its tasks back
relations:
- decomposes: epic:simulator-and-search
- informed_by: story:architecture-references
scope:
- confidence: cited
  path: CHANGELOG.md
- confidence: cited
  path: crates/agenticspec-sim/src/check.rs
- confidence: cited
  path: crates/agenticspec-sim/src/nest.rs
- confidence: cited
  path: crates/agenticspec-sim/src/sim.rs
- confidence: cited
  path: crates/agenticspec-sim/tests
revision: 9
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T23:22:41Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T23:22:41Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-30T06:21:50Z", actor: "human:operator", revision: 9, decided_on: {"recorded":{"test_result":1}}}
---
## Problem

R160 (an adopter modelling an operations setup, read against main 658f9d7; its Q1, N7): an outer architecture nests one of several team modules by `ref` and
`digest` (story:architecture-references), each with the same border. A nested module is fixed for
the whole run: it cannot be switched off and on, and nothing says where its claimed and queued
tasks go when it is. A module swapped mid-day cannot be simulated.

## Outcome

A nested module part can be inactive for a window of the run, with a hand-back destination on the
outer architecture: a part setting `active: {from, until}` and `handback: <border part>`, or the
equivalent fault kind. While it is off, its claimed and queued tasks go to the hand-back part and
it takes none; parts outside it do not fail. `result.json` counts `handed_back`. Architectures
without the setting keep their `result.json` byte for byte.

## Acceptance

A run with the module off from hour 4 to 8 loses no task (`tasks_arrived` = done + open) and
reports a `handed_back` count; `sim check` refuses a hand-back part that is not on the outer
architecture. Each test under 5 s; builds and tests through `slot`.

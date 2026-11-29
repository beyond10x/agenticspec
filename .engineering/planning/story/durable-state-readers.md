---
format: aep.planning-md/3
id: story:durable-state-readers
kind: story
status: proposed
title: A runtime's durable state names its outside readers
relations:
- decomposes: epic:architecture-deployment
- informed_by: story:durable-state-writers
scope:
- confidence: cited
  path: blocks/settings.yaml
- confidence: cited
  path: crates/agenticspec-sim/src/check.rs
- confidence: cited
  path: crates/agenticspec-sim/src/deploy
- confidence: cited
  path: crates/agenticspec-sim/src/settings.rs
- confidence: cited
  path: crates/agenticspec-sim/tests
revision: 3
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T23:00:44Z", actor: "human:operator", revision: 2}
---
## Problem

R158 (adopter's R23, G38): an adopter modelling an operations setup, read against main 658f9d7.
Besides `state_writers`, a runtime's durable state should name the programs outside it that read
it. Example: a session follows a chat file in the state directory; a guard reads a pick file
before a post. Only `durable_state` and `state_writers` exist (`blocks/settings.yaml:105-106`).
`story:durable-state-writers` added the writers.

## Outcome

Setting `state_readers` (string list, only beside `durable_state: true`), carried in the bundle's
claim like the writers.

## Acceptance

- `sim check` refuses `state_readers` without `durable_state: true`.
- The bundle's claim lists the readers.
- Builds and tests through `slot`; no test over 60 s, the test step within 120 s.

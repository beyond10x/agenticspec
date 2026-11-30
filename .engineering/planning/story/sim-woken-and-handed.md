---
format: aep.planning-md/3
id: story:sim-woken-and-handed
kind: story
status: implemented
title: The simulator runs a part that is both woken by triggers and handed tasks
relations:
- decomposes: epic:simulator-and-search
scope:
- confidence: cited
  path: CHANGELOG.md
- confidence: cited
  path: crates/agenticspec-sim/src/sim/swarm.rs
- confidence: cited
  path: crates/agenticspec-sim/tests
revision: 7
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T22:52:59Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T22:52:59Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-30T06:10:51Z", actor: "human:operator", revision: 7, decided_on: {"recorded":{"test_result":1}}}
---
## Problem

R133 (an adopter designing an architecture on main 658f9d7): `agenticspec sim run` refuses a
runtime part that a trigger wakes and that also receives runs over an `order` or `run` link:
"part `X` is woken by a trigger, so the order or run link from `Y` cannot hand it tasks"
(`crates/agenticspec-sim/src/sim/swarm.rs`, the check after the output of each worker is chosen).
A runtime that both reacts to events and takes handed work, such as a control plane's run queue,
cannot be simulated, so the adopter's simulated numbers leave it out.

## Outcome

A worker's input can be both: woken by its triggers and handed tasks over `order` or `run` links.
Each task it takes is counted under the input it came from. An architecture that the simulator ran
before keeps its `result.json` byte for byte.

## Acceptance

A test architecture with a part woken by an `on_event` trigger and handed tasks over a `run` link
simulates, its result counts both inputs, and every committed `result.json` is unchanged.
Each test under 5 s; builds and tests through `slot`.

---
format: aep.planning-md/3
id: story:sim-runtime-process-steps
kind: story
status: proposed
title: The simulator draws a runtime's steps from its linked process
relations:
- decomposes: epic:simulator-and-search
- informed_by: story:simulator-fidelity
scope:
- confidence: cited
  path: CHANGELOG.md
- confidence: cited
  path: blocks/settings.yaml
- confidence: cited
  path: crates/agenticspec-sim/src/settings.rs
- confidence: cited
  path: crates/agenticspec-sim/src/sim
- confidence: cited
  path: crates/agenticspec-sim/src/sim.rs
- confidence: cited
  path: crates/agenticspec-sim/tests
revision: 3
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T23:00:43Z", actor: "human:operator", revision: 2}
---
## Problem

R155 (adopter's R20, G19): an adopter modelling an operations setup, read against main 658f9d7. A
runtime part linked to a process part executes runs whose steps (count, kind program, agent or
person, model budget) come from that process, not from the profile role. Example: a daemon runs a
protocol of 2 program steps, 1 agent step and 1 person step. Today "the simulator follows no
process a task names" (`crates/agenticspec-sim/src/scenario.rs:1529`).

`story:simulator-fidelity` runs a process part a trigger wakes; this story makes a runtime's runs
follow its linked process.

## Outcome

- Process part settings for its step kinds.
- The simulator reads them for a runtime linked to that process, and falls back to the role when
  none is linked.

## Acceptance

- `sim run` of a runtime linked to that process reports `run_steps` = 4 per run and `person_steps`
  = 1, with model calls only on the agent step.
- Every committed `result.json` without such a link is unchanged. Each test under 5 s; builds and
  tests through `slot`, no test over 60 s, the test step within 120 s.

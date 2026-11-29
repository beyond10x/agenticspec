---
format: aep.planning-md/3
id: story:sim-trigger-conditions
kind: story
status: proposed
title: The simulator evaluates a trigger's condition, and an on_event trigger names a declared event
relations:
- decomposes: epic:simulator-and-search
- informed_by: story:sim-bus-events
- informed_by: story:simulator-fidelity
scope:
- confidence: cited
  path: CHANGELOG.md
- confidence: cited
  path: blocks/settings.yaml
- confidence: cited
  path: crates/agenticspec-sim/src/check.rs
- confidence: cited
  path: crates/agenticspec-sim/src/settings.rs
- confidence: cited
  path: crates/agenticspec-sim/src/sim.rs
- confidence: cited
  path: crates/agenticspec-sim/src/sim/swarm.rs
- confidence: cited
  path: crates/agenticspec-sim/tests
revision: 3
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T23:00:42Z", actor: "human:operator", revision: 2}
---
## Problem

R153 (adopter's R18, G15 remainder, G20): an adopter modelling an operations setup, read against
main 658f9d7. The typed trigger condition must be evaluated by something a scenario can check, and
an `on_event` trigger must name an event the format declares. Example: "entities of kind K in
state S where field F = v start protocol P"; a misspelt `event_name` is refused at check time.

- Nothing in `crates/agenticspec-sim/src/sim.rs`, `src/sim/swarm.rs` or `src/check.rs` reads a
  condition.
- `event_name` is a free string (`blocks/settings.yaml:125`; `blocks/10-evaluation/kpi.yaml:37-38`).

`story:sim-bus-events` delivers events over a bus to `on_event` triggers; this story makes a
firing depend on the trigger's condition over the event's fields and checks the event's name.

## Outcome

- A part declares the events it emits (setting `emits: [Name]`).
- `sim check` refuses an `event_name` no reachable part emits (`event_unknown`).
- The simulator fires a trigger only when its `condition` holds over the event's fields; one test
  per condition form (all, any).

## Acceptance

- `sim check` of a trigger on `agentic.x.NotEmitted`: `event_unknown`.
- Test `condition-false-no-firing`: an event with F = w and condition F = v: no firing; with F = v:
  one firing.
- Every committed `result.json` is unchanged. Each test under 5 s; builds and tests through `slot`,
  no test over 60 s, the test step within 120 s, a pool job over 10 minutes is killed.

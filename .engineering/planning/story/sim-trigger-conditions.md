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
revision: 4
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

## Adopter request, 2026-11-30

An adopter: the simulator ignores an `on_event` trigger's condition, so a rule fires on every
new task and the run-spend figure is only an upper bound (218 vs 190 USD/day over 4 seeds).
Simulated tasks carry few of the fields a real condition reads, so the trigger can also declare
the share of matched events its condition holds for (setting `condition_share`, 0 to 1), drawn
from the run's seeded stream.

## Outcome

- A part declares the events it emits (setting `emits: [Name]`).
- `sim check` refuses an `event_name` no reachable part emits (`event_unknown`).
- The simulator fires a trigger only when its `condition` holds over the event's fields; one test
  per condition form (all, any).
- Where the condition reads a field the simulated event does not carry, the trigger fires on the
  declared `condition_share` of matched events; `sim check` refuses such a trigger without a share
  (`condition_unmodelled`) and a share outside 0 to 1 (`share_invalid`).

## Acceptance

1. Given a trigger on `agentic.x.NotEmitted`, when `sim check` runs, it refuses with
   `event_unknown`.
2. Test `condition-false-no-firing`: an event with F = w and a condition F = v gives no firing; an
   event with F = v gives one firing.
3. Test `condition-any`: a condition `any: [F = v, G = u]` fires on an event with G = u only.
4. Given a condition over a field the simulated event does not carry and no `condition_share`,
   `sim check` refuses with `condition_unmodelled`.
5. Given `condition_share: 1.5`, `sim check` refuses with `share_invalid`.
6. Test `condition-share`: 1,000 matched events and `condition_share: 0.25` give between 220 and
   280 firings; the same seed gives the same count twice.
7. Test `condition-share-spend`: a run with `condition_share: 0.5` books less `cost_usd` on the
   trigger's target part than the same run with no condition.
8. Given every committed experiment whose triggers declare no condition, its `result.json` is the
   same bytes as before.
9. Given the test step, each new test runs under 5 s, no test runs over 60 s and the step ends
   within 120 s.

Builds and tests through `slot`; a pool job over 10 minutes is killed.

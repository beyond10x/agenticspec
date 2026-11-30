---
format: aep.planning-md/3
id: story:sim-trigger-conditions
kind: story
status: implemented
title: The simulator evaluates an on_event trigger's condition, or a declared share of it
relations:
- decomposes: epic:simulator-and-search
- informed_by: story:sim-bus-events
- informed_by: story:simulator-fidelity
- depends_on: story:time-source-block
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
revision: 10
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T23:00:42Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-30T03:00:21Z", actor: "human:operator", revision: 9}
- {from: "active", to: "implemented", at: "2026-11-30T06:10:53Z", actor: "human:operator", revision: 10, decided_on: {"recorded":{"test_result":1}}}
---
## Problem

R153 (adopter's R18, G15 remainder, G20): an adopter modelling an operations setup. The typed
trigger condition (`agentic.trigger.Condition`, `blocks/7-collaboration/trigger.yaml:88-95`) is
evaluated by nothing a scenario can check.

Adopter request, 2026-11-30: the simulator ignores an `on_event` trigger's condition, so a rule
fires on every new task and the run-spend figure is only an upper bound (218 vs 190 USD/day over
4 seeds). The simulator must read the condition, or take a declared share of the events it matches.

What is there:
- `fires_on(kind, part)` (`crates/agenticspec-sim/src/sim/swarm.rs:113`) sees only the timeline
  kind and the part; a timeline `Stamp` (`sim/script.rs:65-79`) holds t, part, kind, task, reply,
  subject and copy, no field values.
- The trigger kind in `blocks/settings.yaml:125-136` has no `condition` setting, and
  `settings.rs` has no setting type that holds a struct.
- An `event_name` the simulation does not emit is already refused when the swarm is built
  (`swarm.rs:269-285`, against `events::TABLE`), not by `sim check`. `emits:` is dropped from
  this story: the simulator emits only the kinds of `events::TABLE`.

## Outcome

- The trigger kind gains two settings in `blocks/settings.yaml`:
  - `condition`: a value of `agentic.trigger.Condition` (`all:` or `any:` of comparisons
    `{field, op, value}`), parsed by a new setting type `condition` in `settings.rs`.
  - `condition_share`: a number from 0 to 1, a simulator parameter beside `model_share`.
- Carried fields: a table `CARRIED` in `events.rs`, beside the trigger rows, names the fields a
  simulated event carries and where each value comes from: `part` (the path of the part the stamp
  is at), defined at every event kind. A trigger already fires only on its `event_name`, so the
  event kind is not a field. Every other field is uncarried. On `part`, `Equal`, `NotEqual`, `Defined`
  (always true) and `NotDefined` (always false) are evaluated; `Less` to `GreaterOrEqual` are
  refused by `sim check` (`op_unsupported`).
- Evaluation, in a new module `sim/condition.rs` so the change to `fires_on` is one call:
  - comparisons on carried fields are evaluated on the event;
  - `all:` with uncarried comparisons fires when the carried ones hold and a draw under
    `condition_share` succeeds;
  - `any:` fires when a carried comparison holds; otherwise, if it has an uncarried comparison,
    when a draw under `condition_share` succeeds.
- The draw uses a stream of its own (`Rng::stream(seed, <trigger index>)`), taken only for a
  trigger with `condition_share`, so a run without one draws the same numbers as before.
- `sim check` refuses:
  - an `event_name` outside `events::TABLE`: `event_unknown` (the build-time refusal in
    `swarm.rs` stays, so `sim run` refuses it too);
  - a condition with an uncarried comparison and no `condition_share`: `condition_unmodelled`;
  - a `condition_share` outside 0 to 1: `share_invalid`;
  - a `condition_share` on a trigger with no uncarried comparison: `share_unused`.

Order: after `story:time-source-block`, which also edits `sim.rs` and `swarm.rs`; no acceptance
item reads time.

## Scope

- `blocks/settings.yaml`, `crates/agenticspec-sim/src/settings.rs`, `src/events.rs`,
  `src/sim/swarm.rs` (`fires_on`), `src/sim/condition.rs` (new), `src/check.rs`,
  `crates/agenticspec-sim/tests`, docs generated from the settings, `CHANGELOG.md`.

## Acceptance

1. Given a trigger with `event_name: agentic.x.NotEmitted`, `sim check` refuses with
   `event_unknown`, and `sim run` of the same experiment still refuses it.
2. Given the committed experiments and the triggers of `tests/cases/fidelity.rs`,
   `tests/cases/bus_events.rs` and `tests/cases/contract.rs` (on `agentic.work.TaskCompleted`),
   `sim check` passes.
3. Test `condition-false-no-firing`: workers `lane-a` and `lane-b`, condition
   `all: [{field: part, op: Equal, value: lane-a}]`; an event at `lane-b` gives no firing, one at
   `lane-a` gives one.
4. Test `condition-any`: workers `lane-a`, `lane-b` and `lane-c`, a trigger on
   `agentic.work.TaskCompleted` with `any: [{field: part, op: Equal, value: lane-a}, {field: part,
   op: Equal, value: lane-c}]` fires on a `task_done` at `lane-c` and not on one at `lane-b`.
5. Given `{field: part, op: Less, value: lane-a}`, `sim check` refuses with `op_unsupported`.
6. Given a condition with a comparison on `customer_tier` and no `condition_share`, `sim check`
   refuses with `condition_unmodelled`.
7. Given `condition_share: 1.5`, `sim check` refuses with `share_invalid`.
8. Given `condition_share: 0.5` on a trigger whose condition reads only `part`, `sim check`
   refuses with `share_unused`.
9. Test `condition-share`: seed 7, 1,000 matched events, a condition on `customer_tier` and
   `condition_share: 0.25` give between 220 and 280 firings; the same seed gives the same count.
10. Test `condition-share-mixed`: `all: [{field: part, op: Equal, value: lane-a}, {field:
    customer_tier, op: Equal, value: gold}]` with `condition_share: 1` fires on every event at
    `lane-a` and on none at `lane-b`.
11. Test `condition-share-spend`: seed 7, policy `parallel` with `max_parallel` above the arrivals,
    `condition_share: 0.5`: the firings are between 45 % and 55 % of the run with no condition,
    and the trigger's target part books between 40 % and 60 % of its `cost_usd` there.
12. Given every committed experiment, whose triggers declare no condition, its `result.json` is the
    same bytes as before.
13. Given the test step, each new test runs under 5 s, no test runs over 60 s and the step ends
    within 120 s. Builds and tests through `slot`; a pool job over 10 minutes is killed.

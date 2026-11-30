---
format: aep.planning-md/3
id: story:sim-trigger-conditions
kind: story
status: proposed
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
revision: 6
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T23:00:42Z", actor: "human:operator", revision: 2}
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
  simulated event carries and where each value comes from: `part` (the stamp's part path) and
  `kind` (the task kind of the stamp's task). Every other field is uncarried.
- Evaluation, in a new module `sim/condition.rs` so the change to `fires_on` is one call:
  - comparisons on carried fields are evaluated on the event;
  - `all:` with uncarried comparisons fires when the carried ones hold and a draw under
    `condition_share` succeeds;
  - `any:` fires when a carried comparison holds; otherwise, if it has an uncarried comparison,
    when a draw under `condition_share` succeeds.
- The draw uses a stream of its own (`Rng::stream(seed, <trigger index>)`), taken only for a
  trigger with `condition_share`, so a run without one draws the same numbers as before.
- `sim check` refuses:
  - an `event_name` outside `events::TABLE`: `event_unknown` (the build-time refusal moves here);
  - a condition with an uncarried comparison and no `condition_share`: `condition_unmodelled`;
  - a `condition_share` outside 0 to 1: `share_invalid`;
  - a `condition_share` on a trigger with no uncarried comparison: `share_unused`.

## Scope

- `blocks/settings.yaml`, `crates/agenticspec-sim/src/settings.rs`, `src/events.rs`,
  `src/sim/swarm.rs` (`fires_on`), `src/sim/condition.rs` (new), `src/check.rs`,
  `crates/agenticspec-sim/tests`, docs generated from the settings, `CHANGELOG.md`.

## Acceptance

1. Given a trigger with `event_name: agentic.x.NotEmitted`, `sim check` refuses with
   `event_unknown`; the committed experiments and `tests/cases` triggers on
   `agentic.work.TaskCompleted` still pass `sim check`.
2. Test `condition-false-no-firing`: condition `all: [{field: kind, op: eq, value: review}]`;
   a matched event of task kind `build` gives no firing, one of kind `review` gives one.
3. Test `condition-any`: `any: [{field: kind, op: eq, value: review}, {field: part, op: eq,
   value: lane-b}]` fires on an event of kind `build` at part `lane-b`.
4. Given a condition with a comparison on `customer_tier` and no `condition_share`, `sim check`
   refuses with `condition_unmodelled`.
5. Given `condition_share: 1.5`, `sim check` refuses with `share_invalid`.
6. Given `condition_share: 0.5` on a trigger whose condition reads only `kind`, `sim check`
   refuses with `share_unused`.
7. Test `condition-share`: seed 7, 1,000 matched events, a condition on an uncarried field and
   `condition_share: 0.25` give between 220 and 280 firings; the same seed gives the same count.
8. Test `condition-share-mixed`: `all: [{field: kind, op: eq, value: review}, {field:
   customer_tier, op: eq, value: gold}]` with `condition_share: 1` fires on every `review` event
   and on no `build` event.
9. Test `condition-share-spend`: seed 7, policy `parallel` with `max_parallel` above the arrivals,
   `condition_share: 0.5`: the firings are between 45 % and 55 % of the run with no condition, and
   the trigger's target part books between 40 % and 60 % of its `cost_usd` there.
10. Given every committed experiment, whose triggers declare no condition, its `result.json` is the
    same bytes as before.
11. Given the test step, each new test runs under 5 s, no test runs over 60 s and the step ends
    within 120 s. Builds and tests through `slot`; a pool job over 10 minutes is killed.

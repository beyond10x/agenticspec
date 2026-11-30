---
format: aep.planning-md/3
id: story:review-trigger-throughput
kind: story
status: implemented
title: A reviewer woken by on_message finishes as many tasks as one fed from the backlog
relations:
- decomposes: epic:simulator-and-search
- informed_by: story:architecture-references
- depends_on: story:trigger-dry-run
- depends_on: story:spend-caps-run-agent
- depends_on: story:time-source-block
scope:
- confidence: cited
  path: CHANGELOG.md
- confidence: cited
  path: crates/agenticspec-sim/src/sim.rs
- confidence: inferred
  path: crates/agenticspec-sim/src/sim/swarm.rs
- confidence: cited
  path: crates/agenticspec-sim/tests
revision: 11
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T23:22:43Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-30T01:23:52Z", actor: "human:operator", revision: 9}
- {from: "active", to: "implemented", at: "2026-11-30T06:37:19Z", actor: "human:operator", revision: 11, decided_on: {"recorded":{"test_result":1}}}
---
## Problem

R163 (an adopter modelling an operations setup, read against main 658f9d7; its Q4, N10): an agent with a `review` link woken by an `on_message` trigger finishes
fewer tasks than the same agent fed from the backlog. Example: 4 workers and a verifier, 4 seeds:
73 tasks done fed from the backlog, 51 woken by the trigger; with `coordination: board` there is
no drop. A verifier variant nested as a module therefore scores low. The cause is not confirmed;
the adopter suspects that rework after a reject waits for the next firing.

## Outcome

The cause is found by a probe first (`aep:diagnosing`), then fixed, so the trigger-woken form
finishes as many tasks as the backlog-fed form within the bound below.

## Acceptance

1. Probe: the cause (file and function, and the run that shows it) is written into this story's
   body under `## Cause` (`aep plan artifact body`) before any fix.
2. Throughput: a test runs both forms of the example over seeds 1 to 4 and computes, per form, the
   mean of `tasks_done` in `result.json`. It asserts the trigger-woken mean is at least 95 % of the
   backlog-fed mean. The test is committed first and fails on the commit the story starts from
   (adopter: 51 against 73); the fix makes it pass and does not change the 95 % bound.
3. Bytes: every committed `result.json` keeps its bytes, or the changed ones are listed in the
   change with the reason (only architectures with an `on_message` trigger on a reviewing part may
   move).

Each test under 5 s; builds and tests through `slot` on the build node.

## Scope

- Probe first; it writes only the `## Cause` section. Landing site after the probe: `crates/agenticspec-sim/src/sim.rs`
  and `crates/agenticspec-sim/src/sim/swarm.rs` (`fire`, `take_firing`, `start_run`,
  `Input::Woken`), inferred.
- `crates/agenticspec-sim/tests`, `CHANGELOG.md`.
- Order: after story:trigger-dry-run (shares trigger firing in `sim/swarm.rs` and `sim.rs`) and
  story:spend-caps-run-agent (run ending in `sim.rs`).

## Cause

`crates/agenticspec-sim/src/sim/swarm.rs`, `work_done`: `end_run` runs before `assign`, and
`end_run` calls `dispatch_firings`, which hands the copy that just finished a new firing;
`assign` would have given that copy its kind's rejected task (`returned[k]`) first. Under load a
rejected task waits until the channel is empty. Under `takes: all`, `end_run` goes straight on
to the next post with the same effect.

The run: both forms of the example over seeds 1 to 4 on ba74e791 (test
`a_reviewed_kind_woken_by_on_message_finishes_as_many_tasks_as_one_fed_from_the_backlog`):
woken 62/53/59/68 tasks done, mean 60.5; backlog-fed 93/85/85/92, mean 88.75; both busy 0.986
of the time, the woken form finishing 96 reviews against 144. With only the `dispatch_firings`
filter added, the woken form gives 93/85/85/92.

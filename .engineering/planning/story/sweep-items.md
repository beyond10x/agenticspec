---
format: aep.planning-md/3
id: story:sweep-items
kind: story
status: proposed
title: 'A firing''s plan and a skip''s reason: the firings of one tick are a sweep'
relations:
- decomposes: epic:building-blocks
- informed_by: story:trigger-dry-run
- informed_by: story:trigger-reactions
scope:
- confidence: cited
  path: blocks/7-collaboration/trigger.yaml
- confidence: cited
  path: blocks/ess-inputs.yaml
- confidence: inferred
  path: blocks/ports.json
- confidence: cited
  path: blocks/scenarios/trigger
- confidence: inferred
  path: docs/blocks/7-collaboration/trigger.md
- confidence: cited
  path: kpis/catalogue.yaml
- confidence: inferred
  path: ui/views
revision: 7
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T23:00:42Z", actor: "human:operator", revision: 2}
---
## Problem

R152 (adopter's R17, G30): an adopter modelling an operations setup, read against main 658f9d7.
One schedule firing plans many items, each started, fixed or skipped with its reason. Example:
every 10 minutes one sweep over open change requests: merge (one run per head), fix (one run per
failed pipeline) or skip with a reason.

What batch p already covers, not repeated here:

- One firing per subject (`story:block-remainders` M28 and M35, `story:trigger-reactions`):
  `FireTrigger` takes a `subject_key`, and a `Firing` carries `subject_key`, `run_id` (set by
  `RecordStart`), `failure` (set by `RecordFailure`) and its trigger's `subject_policy`
  (`blocks/7-collaboration/trigger.yaml:233-285`); a second firing for a subject is refused,
  queued or replaced by that policy (scenarios `subject-one-run`, `subject-firing-open`,
  `same-subject-each-policy` under `blocks/scenarios/trigger`). A started firing names a run or a
  session (`StartWithoutRun`).
- The subjects a trigger would fire for, listed without firing (`DryRunTrigger`,
  `story:trigger-dry-run`, scenarios `dry-run-two-subjects`, `dry-run-no-subject`).

So a sweep is the firings of one tick, one per subject: the scheduler fires the trigger once per
open change request, with the tick and that request's key. A sweep item is such a firing, and the
sweep has no firing or run of its own. The `SweepItem` entity of the earlier draft would repeat
`Firing`, and is dropped.

What remains:

- A skip says no why: `SkipFiring` takes only `firing_id` (`trigger.yaml:1098-1120`), and
  `FiringSkipped` carries `firing_id` and `trigger_id`.
- A firing records no plan: the trigger's reaction is one per trigger, so nothing records that the
  sweep chose `merge` for one subject and `fix` for another.

## Outcome

- `Firing` gains `plan: Optional<agentic.shared.Name>`: what the scheduler chose to do for the
  subject, in the process's own word, such as `merge` or `fix`. `FireTrigger` takes it as an
  optional input and sets it in each outcome that creates a firing (`skipped`, `queued`, `fired`);
  `TriggerFired` gains `plan`.
- `Firing` gains `skip_reason: Optional<String>`. `SkipFiring` takes `reason: Optional<String>`
  and sets `skip_reason` in `skipped`; `FiringSkipped` gains `reason: Optional<String>`. A skip by
  `SkipFiring` without a reason is refused: outcome `reason-missing`, input-only `when:` over
  `not defined(reason)`, declared first; new error `SkipReasonMissing` (field `firing_id`). A
  firing that `FireTrigger` itself records as skipped (policy Skip at its limit) keeps no reason:
  the limit is the reason.
- The `Firings` view gains `plan` and `skip_reason`.
- The existing scenario `same-subject-each-policy` gives its `SkipFiring` a reason
  (`subject already running`).

`ess specify validate --strict-requires` (0.99.22) accepted these on a copy of the blocks; without
a reason, `same-subject-each-policy` was refused (ESS-AUTHOR-041), which the scenario change above
answers.

## Scope

- `blocks/7-collaboration/trigger.yaml`: the fields, inputs, outcome, error, event fields and view
  fields above.
- `blocks/scenarios/trigger`: the new scenario, and the reason in `same-subject-each-policy.yaml`;
  the new one listed in `blocks/ess-inputs.yaml`.
- `kpis/catalogue.yaml`: a KPI for `SkipReasonMissing` where `scripts/check-kpis.sh` requires it.
- Generated files through `task docs:generate` (`docs/blocks/7-collaboration/trigger.md`,
  `blocks/ports.json`, `ui/views`).

## Shared surfaces

No other open story has `trigger.yaml` in its scope. The bundles' `trigger.firing` protocols
(`FireTrigger (... | SkipFiring)`) keep their shape.

## Not in this story

- An entity per sweep item, or a firing of the sweep itself (above).
- A plan the trigger checks: the plan is a name the scheduler states, as `subject_key` is.
- A reason on a skip `FireTrigger` makes at its limit.
- The simulator modelling a sweep.

## Acceptance

ESS checks a scenario's views once, after its whole timeline. A step item below is that step's
outcome, error or event; a view item holds at the end of its scenario. Steps 1-6 of
`sweep-plans-per-subject` are steps 1-6 of `blocks/scenarios/trigger/schedule-queue-and-skip.yaml`
(a principal, an agent, revision `00000000-0000-4000-8000-0000000003a3`, a schedule created,
checked and enabled, on 2026-11-27 from 09:00:00Z, next fire at 2026-11-28T01:00:00Z).

1. Scenario `sweep-plans-per-subject` (7 `CreateTrigger` kind `OnSchedule` on the schedule,
   reaction `Wake`, revision `...03a3`, policy `Parallel`, max_parallel 3, subject_policy
   `Refuse`, captured W; 8 `EnableTrigger` W; at 2026-11-28T01:00:00Z, each with tick
   2026-11-28T01:00:00Z: 9 `FireTrigger` `00000000-0000-4000-8000-0000000008d1` subject_key
   `cr-41`, plan `merge`; 10 `FireTrigger` `...08d2` subject_key `cr-42`, plan `fix`; 11
   `FireTrigger` `...08d3` subject_key `cr-43`, plan `skip`; 12 `RecordStart` `...08d1` run_id
   `00000000-0000-4000-8000-0000000008b1`; 13 `RecordStart` `...08d2` run_id `...08b2`; 14
   `SkipFiring` `...08d3` without reason; 15 `SkipFiring` `...08d3` reason `draft`), step 9:
   outcome `fired`.
2. Same scenario, step 9: event `TriggerFired` with `plan: merge`.
3. Same scenario, step 14: refused `SkipReasonMissing`.
4. Same scenario, step 14: no `FiringSkipped` event.
5. Same scenario, step 15: outcome `skipped`.
6. Same scenario, step 15: event `FiringSkipped` with `reason: draft`.
7. At the end of `sweep-plans-per-subject`: the `Firings` row of `...08d1` has `plan: merge`.
8. At the end of `sweep-plans-per-subject`: the `Firings` row of `...08d1` has
   `run_id: 00000000-0000-4000-8000-0000000008b1`.
9. At the end of `sweep-plans-per-subject`: the `Firings` row of `...08d2` has `plan: fix`.
10. At the end of `sweep-plans-per-subject`: the `Firings` row of `...08d3` has
    `skip_reason: draft`.
11. At the end of `sweep-plans-per-subject`: the `Firings` row of `...08d3` has `state: Skipped`.
12. At the end of `sweep-plans-per-subject`: the `RecentFirings` view of W has 3 rows.
13. Scenario `same-subject-each-policy`, its `SkipFiring` of
    `00000000-0000-4000-8000-000000000772` with reason `subject already running`: outcome
    `skipped`.
14. `task check:blocks` passes (it runs `ess specify validate --path blocks --strict-requires`),
    with the other trigger scenarios unchanged.
15. The test step: no test over 60 s, the step within 120 s.

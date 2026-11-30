---
format: aep.planning-md/3
id: story:guard-readings-and-model-hold
kind: story
status: implemented
title: A guard reading of another system refuses an install; a model hold leaves agent steps skipped
relations:
- decomposes: epic:building-blocks
- depends_on: story:runs-open-refusals
- depends_on: story:run-step-terms
scope:
- confidence: cited
  path: blocks/0-foundation/shared.yaml
- confidence: cited
  path: blocks/3-capability/time-source.yaml
- confidence: cited
  path: blocks/5-work/work.yaml
- confidence: cited
  path: blocks/9-composition/deployment.yaml
- confidence: cited
  path: blocks/ess-inputs.yaml
- confidence: inferred
  path: blocks/ports.json
- confidence: cited
  path: blocks/scenarios/deployment
- confidence: cited
  path: blocks/scenarios/work
- confidence: inferred
  path: docs/blocks/3-capability/time-source.md
- confidence: inferred
  path: docs/blocks/5-work/work.md
- confidence: inferred
  path: docs/blocks/9-composition/deployment.md
- confidence: inferred
  path: ui/views
revision: 11
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T23:00:41Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-30T10:26:24Z", actor: "human:operator", revision: 10}
- {from: "active", to: "implemented", at: "2026-11-30T14:19:43Z", actor: "human:operator", revision: 11, decided_on: {"recorded":{"test_result":1}}}
---
## Problem

R150 (adopter's R15, G31, G32): an adopter modelling an operations setup, read against main
658f9d7. A guard reading another system can answer yes, no or unreadable, and unreadable refuses; a
hold can let runs go on with their model steps skipped, and lifting it does not reopen a terminal
budget. Example: "is a run live", read from the runner, unreadable means install refuses; while a
model hold stands, an investigation runs with its judge step off.

What batch p already covers, not repeated here:

- No install while a run on the runtime is open, when the runs are this block's own rows:
  `InstallRevision` refuses with `RunsOpen` over the open `ArchitectureRun` rows of the runtime
  (`blocks/9-composition/deployment.yaml:562-572`; scenario
  `blocks/scenarios/deployment/no-install-while-runs-open.yaml`, `story:runs-open-refusals`).
- Recording that something could not be read: `RecordUnreadableResult` for a tool call's result
  (`blocks/4-agent/harness.yaml:1621`) and `RecordUnreadableAnswer` for a question's answer
  (`blocks/7-collaboration/question.yaml:634`), each with its `read_failure`.

What remains:

- No guard reads an answer from another system: nothing records "is a run live" as the runner
  answered it, and nothing refuses an install on that answer, yes or unreadable.
- No hold exists. A step is recorded once, after it ended (`RecordStep`,
  `blocks/5-work/work.yaml:1057-1131`; there is no start-step command, `story:run-step-terms`), its
  kind is `Program`, `Agent`, `Person` or `Child` (`work.yaml:58-65`), and `Skipped` is already a
  `StepResult` the worker states (`:67-69`).

## Outcome

A guard reading, in `agentic.time_source` (`blocks/3-capability/time-source.yaml`, layer 3):

- Placed there because its writers and its reader both reach it: the block already records what a
  runtime read from a source (`TimeReading`, `:54-77`); a harness (layer 4) or question (layer 7)
  that records an unreadable result may bind to it, and `InstallRevision` (layer 9) reads it. A
  block of its own was not taken: it would need its own docs page, views, KPIs and simulator rows.
  The block summary says it holds both reads.
- New enum `ReadAnswer [Yes, No, Unreadable]` and identity `GuardReadingId` (a newtype of `Uuid`
  in the block, as `TimeReadingId`).
- New entity `GuardReading` (`guard: agentic.shared.Name`, such as `runs-open`; `subject: String`,
  what it read about, such as a runtime's name; `answer: ReadAnswer`; `read_failure:
  Optional<String>`; `read_at: Timestamp`), lifecycle `Recorded` only.
- New command `RecordGuardReading` (actor `Reader`; inputs `guard_reading_id`, `guard`,
  `subject`, `answer`, `read_failure`, `at`), outcomes in this declared order:
  - `read-failure-missing`: input-only `when:` over
    `all: [answer == Unreadable, not defined(read_failure)]`, new error `ReadFailureMissing`;
  - `repeated`: `existing_instance`, new error `GuardReadingExists`;
  - `recorded`: creates the reading, emits `GuardReadingRecorded` (`guard_reading_id`, `guard`,
    `subject`, `answer`).
- New view `GuardReadings` (every field and `state`).
- How it relates to the two existing writers: a runtime whose read of a guard came back as a tool
  result it could not read records `RecordUnreadableResult` for the call and `RecordGuardReading`
  with `answer: Unreadable` and the same `read_failure`. No binding is added: `ToolResultNotRead`
  names no guard.

`InstallRevision` reads one reading (`deployment.yaml:514-589`):

- New input `guard_reading_id: Optional<agentic.time_source.GuardReadingId>`: the reading of
  `runs-open` the installer took from the runner. An install that names none is checked against
  this block's own runs only, as today.
- `unknown-reading` (`when_related` via `input.guard_reading_id`, `exists: false`), declared after
  `unknown-replaced` with the other existence checks; new error `UnknownGuardReading`.
- After `runs-open`, before `installed`: `reading-unreadable` (predicate `answer == Unreadable`),
  new error `GuardUnreadable` (field `runtime_id`); then `reading-runs-live` (predicate
  `answer == Yes`), the existing error `RunsOpen`. A reading `No` installs.

A model hold, in `agentic.work` (`blocks/5-work/work.yaml`, layer 5):

- What a model step is: a step of kind `Agent`, which a harness session carries out through model
  calls. `StepKind` gains no value. A `Program` step that calls a model is not held (below).
- New identity `agentic.shared.ModelHoldId`; new entity `ModelHold` (`process_id:
  agentic.shared.ProcessId` with relation `references` `agentic.process.Process`, `reason:
  String`, `placed_at: Timestamp`), lifecycle `Standing` to `Lifted` (transition `lift`).
- New commands, actor `Requester`:
  - `PlaceModelHold` (`model_hold_id`, `process_id`, `reason`, `at`): `already-placed`
    (`existing_instance`, new error `ModelHoldExists`), then `placed`, emits `ModelHoldPlaced`;
  - `LiftModelHold` (`model_hold_id`, `at`): `unknown` (new error `ModelHoldNotFound`), `lifted`
    (emits `ModelHoldLifted`), `wrong-state` (new error `ModelHoldStateConflict`).
- The guarded command is `RecordStep`. It gains the input `process_id:
  Optional<agentic.shared.ProcessId>`, the run's process stated again by the worker, so the hold's
  key is on the input. Two outcomes, after `run-ended` and before `recorded`:
  - `wrong-process`: `when_related` via `input.run_id`, predicate
    `all: [defined(process_id), any: [not defined(input.process_id), process_id != input.process_id]]`:
    a step of a run that follows a process names that process; new error `StepProcessMismatch`
    (field `run_id`);
  - `model-step-held`: a row-set guard over `ModelHold` with `all: [defined(input.process_id),
    process_id == input.process_id, state == Standing, input.kind == Agent, input.result !=
    Skipped]`, `exists: true`; new error `ModelStepHeld` (fields `step_id`, `action`).
  So while a hold on the run's process stands, an `Agent` step is recorded only as `Skipped`, and
  every other kind as before.
- New view `ModelHolds` (`model_hold_id`, `process_id`, `reason`, `placed_at`, `state`).

`ess specify validate --strict-requires` (0.99.22) accepted both parts on a copy of the blocks, and
`scripts/check-layers.sh` passed on it. `RecordStep` creates its step, so it reads the run and the
hold set; the key is on the input, so `ess-blocker:one-related-row` does not apply.

## Scope

- `blocks/3-capability/time-source.yaml`: the enum, identity, entity, command, errors, event, view,
  the `Reader` actor's `may` list and the block summary.
- `blocks/9-composition/deployment.yaml`: the input, three outcomes and two errors of
  `InstallRevision`.
- `blocks/0-foundation/shared.yaml`: `ModelHoldId`.
- `blocks/5-work/work.yaml`: the entity, commands, errors, events, view, the `RecordStep` input and
  outcomes, the `Requester` actor's `may` list.
- Authored scenarios under `blocks/scenarios/deployment` and `blocks/scenarios/work`, listed in
  `blocks/ess-inputs.yaml`.
- Generated files through `task docs:generate` (`docs/blocks/3-capability/time-source.md`,
  `docs/blocks/5-work/work.md`, `docs/blocks/9-composition/deployment.md`, `blocks/ports.json`,
  `ui/views`).

## Shared surfaces

- `story:run-step-terms` (active) adds inputs and the input-only refusal `person-not-switchable`,
  declared first, to `RecordStep`. This story's two outcomes are declared after `run-ended`, which
  follows that refusal; it lands after `story:run-step-terms` (edge `depends_on`) and reads none of
  its fields.
- `story:route-needs-and-model-rank` changes `StartRun` and the process block in `work.yaml`'s
  directory; it calls a process with `needs_model: false` one whose steps make no model call.
  Neither story reads the other's fields; no edge.
- `story:runs-open-refusals` (implemented) owns `runs-open` and `RunsOpen`; this story reads them
  (edge `depends_on`).
- `blocks/ess-inputs.yaml`: this story and `story:route-needs-and-model-rank` both add
  `scenarios/work/*` entries. This story inserts its work entries directly after
  `scenarios/work/run-ends-with-declared-outcome.yaml` and its deployment entries directly after
  `scenarios/deployment/no-install-while-runs-open.yaml`; `story:route-needs-and-model-rank`
  inserts its work entries directly after `scenarios/work/run-capped-by-budget.yaml`. The two
  hunks do not touch; no edge.
- Kept as one story, not split into guard reading and model hold (D-r2, taken on default):
  `story:run-step-terms` is implemented in PR #75, which merges before batch r starts, so a split
  saves no wait.

## Not in this story

- Lifting a hold and an exhausted budget. A hold is a row of `agentic.work`; budgets are rows of
  `agentic.authority` (layer 6), which `LiftModelHold` does not touch. Nothing reopens a budget, so
  there is nothing to refuse.
- A hold on one action of a process, or on a `Program` step that calls a model.
- Checking that a reading's `subject` names the runtime installed on, or that its `guard` is
  `runs-open`: the reading holds them as text (a `RuntimeId` is layer 8, above the reading's
  block), and the installer states them, as `ApproveDecision` states `tool_call_id`.
- A reading going stale: comparing `now` with `read_at` plus a stored limit is
  `ess-blocker:guard-arithmetic`'s form; the installer names a fresh reading.
- A binding from `ToolResultNotRead` or the question's unreadable answer to `RecordGuardReading`.

## Acceptance

ESS checks a scenario's views once, after its whole timeline. A step item below is that step's
outcome, error or event; a view item holds at the end of its scenario.

Steps 1-6 of `guard-reading-install`, on 2026-12-01 from 09:00:00Z, are steps 1-6 of
`blocks/scenarios/deployment/no-install-while-runs-open.yaml`: `CreateArchitecture` `review-desk`;
`AddPart` `owner`; `CommitRevision` twice (revisions 1 and 2); `RegisterRuntime` `desk-runtime`
(runtime T); `InstallRevision` revision 1 on T, binding `sha256-binding-1`: `installed` (I1).

1. Scenario `guard-reading-install` (from 10:00:00Z: 7 `RecordGuardReading`
   `00000000-0000-4000-8000-0000000007e1` guard `runs-open`, subject `desk-runtime`, answer
   `Unreadable`, no read_failure; 8 the same with read_failure `runner did not answer`; 9
   `RecordGuardReading` `00000000-0000-4000-8000-0000000007e1` guard `runs-open`, subject
   `desk-runtime`, answer `Unreadable`, read_failure `runner did not answer`, the input of step 8
   again; 10 `RecordGuardReading` `...07e2` answer `Yes`; 11 `RecordGuardReading` `...07e3` answer
   `No`; 12 `DrainInstallation` I1; then `InstallRevision` revision 2 on T, binding
   `sha256-binding-2`, replaces I1: 13 with guard_reading_id `...07e9`, never recorded; 14 with
   `...07e1`; 15 with `...07e2`; 16 with `...07e3`), step 7: refused `ReadFailureMissing`.
2. Same scenario, step 8: outcome `recorded`.
3. Same scenario, step 8: event `GuardReadingRecorded` with `answer: Unreadable`.
4. Same scenario, step 9: refused `GuardReadingExists`.
5. Same scenario, step 13: refused `UnknownGuardReading`.
6. Same scenario, step 14, reading `Unreadable`: refused `GuardUnreadable`.
7. Same scenario, step 14: no `RevisionInstalled` event.
8. Same scenario, step 15, reading `Yes`: refused `RunsOpen`.
9. Same scenario, step 16, reading `No`: outcome `installed`.
10. At the end of `guard-reading-install`: the `GuardReadings` row of `...07e1` has
    `read_failure: runner did not answer`.
11. At the end of `guard-reading-install`: the `GuardReadings` row of `...07e2` has `answer: Yes`.
12. At the end of `guard-reading-install`: the `GuardReadings` row of `...07e3` has `answer: No`.

Steps 1-7 of `model-hold`, on 2026-12-01 from 09:00:00Z, are steps 1-7 of
`blocks/scenarios/work/run-records-steps.yaml`: a principal, an agent, revision
`00000000-0000-4000-8000-00000000e001`, process `00000000-0000-4000-8000-00000000c001`
(`release-notes`), a task on it, assignment `00000000-0000-4000-8000-00000000d001` offered and
activated.

13. Scenario `model-hold` (8 `StartRun` on `...d001` with process_id `...c001`; 9 `PlaceModelHold`
    `00000000-0000-4000-8000-0000000007f1` on `...c001`, reason `provider outage`; then
    `RecordStep` on the run: 10 `00000000-0000-4000-8000-0000000007a1` action `judge`, kind
    `Agent`, result `Passed`, process_id `...c001`; 11 the same with result `Skipped`; 12
    `...07a2` action `collect`, kind `Program`, result `Passed`, process_id `...c001`; 13
    `...07a3` action `judge`, kind `Agent`, result `Skipped`, no process_id; 14 `LiftModelHold`
    `...07f1`; 15 `RecordStep` `...07a4` action `judge`, kind `Agent`, result `Passed`, process_id
    `...c001`; 16 `LiftModelHold` `...07f1`; 17 `PlaceModelHold` `...07f1` again), step 10:
    refused `ModelStepHeld`.
14. Same scenario, step 11: outcome `recorded`.
15. Same scenario, step 12, a `Program` step under the hold: outcome `recorded`.
16. Same scenario, step 13: refused `StepProcessMismatch`.
17. Same scenario, step 14: event `ModelHoldLifted`.
18. Same scenario, step 15, after the lift: outcome `recorded`.
19. Same scenario, step 16: refused `ModelHoldStateConflict`.
20. Same scenario, step 17: refused `ModelHoldExists`.
21. At the end of `model-hold`: the `Steps` row of `...07a1` has `result: Skipped`.
22. At the end of `model-hold`: the `ModelHolds` row of `...07f1` has `state: Lifted`.
23. `task check:blocks` passes (it runs `ess specify validate --path blocks --strict-requires` and
    `task check:layers`), with `no-install-while-runs-open`, `run-records-steps` and the other
    deployment and work scenarios unchanged.
24. The test step: no test over 60 s, the step within 120 s.

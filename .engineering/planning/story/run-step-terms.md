---
format: aep.planning-md/3
id: story:run-step-terms
kind: story
status: implemented
title: A run's end cause and a step's effect, result name, exit code, time-out, start time and person switch
relations:
- decomposes: epic:building-blocks
- depends_on: story:block-remainders
scope:
- confidence: cited
  path: blocks/5-work/work.yaml
- confidence: cited
  path: blocks/ess-inputs.yaml
- confidence: inferred
  path: blocks/ports.json
- confidence: cited
  path: blocks/scenarios/work
- confidence: inferred
  path: docs/blocks/5-work/work.md
- confidence: cited
  path: kpis/catalogue.yaml
- confidence: inferred
  path: ui/views
revision: 10
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T23:00:38Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-30T07:04:08Z", actor: "human:operator", revision: 9}
- {from: "active", to: "implemented", at: "2026-11-30T10:05:42Z", actor: "human:operator", revision: 10, decided_on: {"recorded":{"test_result":1}}}
---
## Problem

R144 (adopter's R9, G5): an adopter modelling an operations setup, read against main 658f9d7. A
run ends with the protocol's own named outcome and a cause; a step has a named result, a read or
write effect, an exit code, a time-out and a start time; a person step is required, not required
or never switchable. Example: a run ends `stopped: spend cap` or `failed: step build exit 2`; a
write step's person approval is switchable to none by the submitter unless the daemon's ceiling
forbids it.

- `Run` holds `outcome`, a fixed `RunOutcome` (`blocks/5-work/work.yaml:20-27`, `:188`), and no
  cause; `EndRun` takes only `run_id`, `outcome` and `at` (`work.yaml:941-978`).
- `StepResult` has 3 values (`work.yaml:66-68`); a `Step` is recorded once, when it has ended,
  with no effect, exit code, time-out or start time (`work.yaml:231-268`, `RecordStep` at
  `:980-1033`).
- Whether a person's approval of a step may be switched off is UNMAPPED (`work.yaml:233-235`).

## Read from `story:block-remainders` M22, not created here

M22 owns, with their inputs and refusals: a process's own outcomes and the run's named outcome
(the run ends with `merged`, refused for an outcome its process does not declare), and the flag
that a step requires a person (refused when the step ends without a person's record). This story
owns only the fields below. They sit beside M22's on the same entity and command (`Run`, `Step`,
`EndRun`, `RecordStep` in `work.yaml`), so this story lands after M22 (edge `depends_on`); its
scenarios give whatever input M22 makes required on these commands and leave M22's person flag
unset. No guard here reads an M22 field.

## Outcome

- New enum `agentic.work.RunEndCause [WallTime, CallLimit, SpendCap, ExitCode, Signal, TimedOut,
  Orphaned, Other]`: what ended the run, beside its outcome. `WallTime` is the run's own time
  limit; `TimedOut` a step's time-out that ended the run; `Orphaned` a forced stop of the runtime.
  No guard ties a cause to an outcome.
- `Run` gains `end_cause: Optional<RunEndCause>` and `failed_step: Optional<agentic.shared.StepId>`
  (the step the run failed at). `EndRun` takes both as optional inputs and sets them in `ended`;
  `RunEnded` and the `Runs` view gain both fields. `Run.outcome` and `RunOutcome` stay as they
  are.
- New enum `agentic.work.StepEffect [Read, Write]`.
- `Step` gains, each an optional input of `RecordStep` set in `recorded` and a field of the
  `Steps` view: `effect: Optional<StepEffect>`, `result_name: Optional<agentic.shared.Name>` (the
  process's name for the result, beside `result`), `exit_code: Optional<Integer>`,
  `timed_out: Optional<Boolean>`, `started_at: Optional<Timestamp>`. `StepRecorded` is unchanged.
- The start time, taken as the smallest change that covers R144: `RecordStep` records
  `started_at` with the step's end. A step still exists only once it has ended (lifecycle
  `Recorded` only); there is no `StartStep` command, no `Started` state and no `StepStarted`
  event. The adopter's need is a start time on a step's record, not a step visible while it runs.
- The person switch lives on `agentic.work.Step` and is recorded by `RecordStep`:
  - new enum `agentic.work.PersonSwitch [Switchable, Never]`: whether the process lets the
    submitter switch this step's person approval to none;
  - `Step.person_switch: Optional<PersonSwitch>` and `Step.person_switched_off: Optional<Boolean>`
    (the submitter switched the approval to none for this run), both optional inputs of
    `RecordStep` and fields of the `Steps` view;
  - `RecordStep` refuses a step whose switch is `Never` and that was switched off: outcome
    `person-not-switchable`, error `PersonNotSwitchable` (fields `step_id`, `action`), `when:`
    over `all: [defined(person_switch), defined(person_switched_off), person_switch == Never,
    person_switched_off == true]`, two inputs. It is declared first, before `no-such-run`: an
    input-only `when:` answers ahead of every related read (ESS-COMMAND-004), so a switched-off
    `Never` step is refused whatever its run.
  - Required and not required stay M22's flag; `PersonSwitch` adds only "may it be switched off".
- How the switch relates to M22's flag: this story only records the switch. A step whose approval
  was switched off is recorded with M22's person-required flag unset, since no person is required
  for it in this run, so M22's refusal (a required step ended without a person's record) does not
  answer for it. Nothing ties the two fields: no guard here reads M22's flag, and M22 cannot read
  these fields (it lands first, edge `depends_on` from this story).

## Scope

- `blocks/5-work/work.yaml`: the enums, fields, inputs, refusal, error, event fields and view
  fields above; the UNMAPPED note at `:233-235` names `PersonSwitch` and the ceiling left out.
- Authored scenarios under `blocks/scenarios/work`, listed in `blocks/ess-inputs.yaml`.
- `kpis/catalogue.yaml`: a KPI for `PersonNotSwitchable` where `scripts/check-kpis.sh` requires it.
- Generated files through `task docs:generate` (`docs/blocks/5-work/work.md`, `blocks/ports.json`,
  `ui/views`).

## Shared surfaces

`blocks/5-work/work.yaml` is in the scope of the active `story:block-remainders` (M22, edge
`depends_on`). `RunEndCause.Orphaned` ends an agent run (`agentic.work.Run`, layer 5);
`story:runs-open-refusals` adds `CancelReason.Orphaned` for an architecture run
(`agentic.deployment.ArchitectureRun`, layer 9). Two entities, two records: a runner that orphans
an architecture run ends its open agent runs with `end_cause: Orphaned`; no guard links them, and
neither story reads the other.

## Not in this story

- The daemon's ceiling that forbids switching a person step off. It would be a setting of the
  runtime (layer 8), which the work block (layer 5) may not read (`scripts/check-layers.sh` rule
  1), and no block holds it today. Dropped here: a runtime whose ceiling forbids the switch records
  the step with `person_switch: Never`, and `PersonNotSwitchable` refuses the switched-off record.
- Exempting a switched-off step from M22's person refusal, or refusing a step that M22 marks
  required and that was switched off without a person's record. Either needs one guard over M22's
  flag and this story's switch; M22 cannot read the switch, and this story keeps to recording it.
  If the adopter's R144 needs the tie, it is a follow-up story that depends on both.
- A check that `failed_step` names a step of this run, and that `started_at` is not after the
  step's `at`: the cause is reported, not judged.
- The simulator modelling end causes, step terms or the person switch.

## Acceptance

ESS checks a scenario's views once, after its whole timeline. A step item below is that step's
outcome, error or event; a view item holds at the end of its scenario. Steps 1-8 of each scenario
are the arrangement of `blocks/scenarios/work/run-records-steps.yaml` up to and including
`StartRun` (a principal, an agent, a revision, process `release-notes`, a task, an assignment
offered and activated, a run started at 2026-12-01T09:00:04Z on session
`00000000-0000-4000-8000-00000000f001`).

1. Scenario `run-failed-at-step` (steps 9-11: `RecordStep` `00000000-0000-4000-8000-00000000a601`,
   action `lint`, kind `Program`, effect `Read`, result `Passed`, result_name `clean`, exit_code 0,
   timed_out false, started_at 2026-12-01T09:00:05Z, at 09:00:20Z; `RecordStep`
   `00000000-0000-4000-8000-00000000a602`, action `build`, kind `Program`, effect `Write`, result
   `Failed`, result_name `compile-error`, exit_code 2, timed_out false, started_at
   2026-12-01T09:00:21Z, at 09:00:40Z; `EndRun` outcome `Failed`, end_cause `ExitCode`,
   failed_step `00000000-0000-4000-8000-00000000a602`, at 09:00:41Z), step 10: outcome `recorded`.
2. Same scenario, step 11: outcome `ended`.
3. Same scenario, step 11: event `RunEnded` with `end_cause: ExitCode` and
   `failed_step: 00000000-0000-4000-8000-00000000a602`.
4. At the end of `run-failed-at-step`: the `Runs` row has `outcome: Failed`.
5. At the end of `run-failed-at-step`: the `Runs` row has `end_cause: ExitCode`.
6. At the end of `run-failed-at-step`: the `Runs` row has
   `failed_step: 00000000-0000-4000-8000-00000000a602`.
7. At the end of `run-failed-at-step`: the `Steps` row of `...a602` has `effect: Write`.
8. At the end of `run-failed-at-step`: the `Steps` row of `...a602` has `result_name: compile-error`.
9. At the end of `run-failed-at-step`: the `Steps` row of `...a602` has `exit_code: 2`.
10. At the end of `run-failed-at-step`: the `Steps` row of `...a602` has
    `started_at: 2026-12-01T09:00:21Z`.
11. At the end of `run-failed-at-step`: the `Steps` row of `...a601` has `effect: Read`.
12. Scenario `run-stopped-at-spend-cap` (steps 9-10: `RecordStep`
    `00000000-0000-4000-8000-00000000a611`, action `test`, kind `Program`, effect `Read`, result
    `Failed`, timed_out true, started_at 2026-12-01T09:00:05Z, at 09:10:05Z; `EndRun` outcome
    `Stopped`, end_cause `SpendCap`, no failed_step, at 09:10:06Z), step 10: outcome `ended`.
13. At the end of `run-stopped-at-spend-cap`: the `Runs` row has `end_cause: SpendCap`.
14. At the end of `run-stopped-at-spend-cap`: the `Runs` view, which holds that one run, satisfies
    `not defined(failed_step)`.
15. At the end of `run-stopped-at-spend-cap`: the `Steps` row of `...a611` has `timed_out: true`.
16. Scenario `person-switch-never` (steps 9-11, kind `Agent`, session
    `00000000-0000-4000-8000-00000000f001`, effect `Write`, result `Passed`: `RecordStep`
    `00000000-0000-4000-8000-00000000a621`, action `deploy`, person_switch `Never`,
    person_switched_off true, at 2026-12-01T09:00:05Z; `RecordStep`
    `00000000-0000-4000-8000-00000000a622`, action `publish`, person_switch `Switchable`,
    person_switched_off true, at 09:00:06Z; `RecordStep` `00000000-0000-4000-8000-00000000a623`,
    action `deploy`, person_switch `Never`, without person_switched_off, at 09:00:07Z), step 9:
    refused `PersonNotSwitchable`.
17. Same scenario, step 9: no `StepRecorded` event.
18. Same scenario, step 10: outcome `recorded`.
19. Same scenario, step 11: outcome `recorded`.
20. At the end of `person-switch-never`: the `Steps` row of `...a622` has
    `person_switched_off: true`.
21. At the end of `person-switch-never`: the `Steps` row of `...a623` has `person_switch: Never`.
22. At the end of `person-switch-never`: the `Steps` view has 2 rows (`...a622`, `...a623`).
23. `task check:blocks` passes (it runs `ess specify validate --path blocks --strict-requires`),
    with `run-records-steps`, `one-open-run` and `run-capped-by-budget` unchanged.
24. The test step: no test over 60 s, the step within 120 s.

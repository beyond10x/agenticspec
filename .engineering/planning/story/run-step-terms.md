---
format: aep.planning-md/3
id: story:run-step-terms
kind: story
status: proposed
title: A run's end cause and a step's effect, result, exit code and person switch
relations:
- decomposes: epic:building-blocks
- informed_by: story:block-remainders
scope:
- confidence: cited
  path: blocks/5-work/process.yaml
- confidence: cited
  path: blocks/5-work/work.yaml
- confidence: cited
  path: blocks/scenarios/work
revision: 3
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T23:00:38Z", actor: "human:operator", revision: 2}
---
## Problem

R144 (adopter's R9, G5): an adopter modelling an operations setup, read against main 658f9d7. A
run ends with the protocol's own named outcome and a cause; a step has a named result, a read or
write effect, an exit code, a time-out and a start time; a person step is required, not required
or never switchable. Example: a run ends `stopped: spend cap` or `failed: step build exit 2`; a
write step's person approval is switchable to none by the submitter unless the daemon's ceiling
forbids it.

- `RunOutcome` is fixed (`blocks/5-work/work.yaml:20-22`).
- `StepResult` has 3 values (`work.yaml:66-68`).
- The person switch is UNMAPPED (`work.yaml:233`).

`story:block-remainders` M22 takes a process's own outcomes and whether a person step is required;
this story adds the end cause, the step terms and the switch that can never be set to none.

## Outcome

- `Run.result`: outcome_name (M22's named outcome), `end_cause: [WallTime, CallLimit, SpendCap,
  ExitCode, Signal, TimedOut, Orphaned, Other]`, `failed_step: Optional`.
- `Step` terms: effect `[Read, Write]`, result_name, exit_code, timed_out, started_at; event
  `StepStarted`.
- Enum `PersonSwitch [Required, NotRequired, Never]` on a process step, with
  `ceiling_allows_none`.

## Acceptance

- Scenario `named-outcome`: `EndRun` with outcome Failed, end_cause ExitCode, failed_step S: the
  run row holds all three.
- Scenario `switch-never`: a step `Never` switchable; a submit setting it to none: refused.
- `ess specify validate --path blocks --strict-requires` and `task check:blocks` pass.

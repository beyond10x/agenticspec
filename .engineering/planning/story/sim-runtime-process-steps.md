---
format: aep.planning-md/3
id: story:sim-runtime-process-steps
kind: story
status: implemented
title: The simulator takes a runtime's steps and their kinds from the process it follows
relations:
- decomposes: epic:simulator-and-search
- informed_by: story:simulator-fidelity
scope:
- confidence: cited
  path: CHANGELOG.md
- confidence: cited
  path: blocks/settings.yaml
- confidence: cited
  path: bundles/sources.sha256
- confidence: cited
  path: crates/agenticspec-docs/src/arch.rs
- confidence: cited
  path: crates/agenticspec-sim/src/check.rs
- confidence: cited
  path: crates/agenticspec-sim/src/sim.rs
- confidence: cited
  path: crates/agenticspec-sim/tests/cases/mod.rs
- confidence: cited
  path: crates/agenticspec-sim/tests/cases/process_steps.rs
- confidence: inferred
  path: docs/architectures/index.md
- confidence: inferred
  path: docs/blocks/5-work/process.md
- confidence: inferred
  path: docs/blocks/8-place/runtime.md
- confidence: inferred
  path: website/static/catalog
revision: 13
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T23:00:43Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-30T11:04:59Z", actor: "human:operator", revision: 12}
- {from: "active", to: "implemented", at: "2026-11-30T14:19:44Z", actor: "human:operator", revision: 13, decided_on: {"recorded":{"test_result":1}}}
---
## Problem

R155 (adopter's R20, G19): an adopter modelling an operations setup, read against main 658f9d7.
A runtime part that follows a process executes runs whose steps (how many, and which are program,
agent or person steps) come from that process, not from the profile role. Example: a daemon runs a
protocol of 2 program steps, 1 agent step and 1 person step.

What is already there, not repeated here:

- A process part given runs (a `run` or `order` link, or a trigger) executes them itself, each run
  `steps` turns of its `role` (`story:simulator-fidelity`; `crates/agenticspec-sim/src/sim.rs:826-831`,
  `:926-931`; setting `steps`, `blocks/settings.yaml:194`).
- A runtime given runs executes `task_turns` of its role, each a model call when it reaches a
  model, and a `question` link adds person steps from the role's `questions_per_task`
  (`crates/agenticspec-docs/src/arch.rs:801`). The result reports `run_steps`, `model_calls` and
  `person_steps` per runtime or process part (`sim.rs:2975-2979`).
- `agentic.work.StepKind` already names `Program`, `Agent`, `Person` and `Child`
  (`blocks/5-work/work.yaml:58-60`).

What remains: nothing links a runtime to a process, and every step of a process is the same kind:
a turn of its role, a model call when the part reaches a model.

## Outcome

- Runtime setting `process` (type `part`): the process part whose program the runtime's runs follow.
- Process settings `agent_steps` and `person_steps` (integers, min 0): how many of its `steps` are
  agent steps and person steps; the rest are program steps. Without either, every step is as
  today: a turn of the role, a model call when the part reaches a model.
- A run of a runtime whose `process` names a process part, or of a process part given runs, takes
  `steps` steps: a program step lasts the role's `turn_seconds` and makes no model call; an agent
  step is a turn of the role with a model call; a person step is a question to the part the
  runtime's (or process part's) `question` link reaches, answered with that part's delay. The role
  is the process's `role`, else the runtime's. Its role's `task_turns` and `questions_per_task`
  are not read.
- A program step is a new `Step::Program` (`enum Step`, `crates/agenticspec-sim/src/sim.rs:1210`),
  handled by its own arm of `advance` (`sim.rs:2089-2235`, beside `Step::Turn | Step::Rework |
  Step::Review` at `:2100` and `Step::Build` at `:2203`): no route, no gateway admission, no
  tokens, no cost and no spend-cap check; it lasts the role's `turn_seconds`, adds to the busy
  time, to `turns` (reported as `run_steps`) and to a new `program_steps` count, and ends with
  `StepDone`. An agent step is a `Step::Turn`, a person step a `Step::Question` (`ask`, `:2497`).
  `start_task` (`sim.rs:1936-2050`) builds the run's steps.
- For a run that follows a process with `agent_steps` or `person_steps`, the chain of the role
  (`sim.rs:1969-2030`) is skipped: `builds_per_task`, `step_pass_first`, `step_pass_after_pass`,
  `step_pass_after_fail`, `rework_turns` and `false_completion` are not read, so the run has no
  `Build` step and the chain adds no `Rework` step (a rework turn is a model call); the run counts
  as passed, so `work_done` starts no rework for a failed chain. The run's `base_turns` is its
  `agent_steps` (0 when only `person_steps` is named). A person step that takes its default
  adds rework as any defaulted question does (`step_done`, `sim.rs:2597-2625`): with the role's
  `default_wrong` chance, `round(rework_share × base_turns)` `Rework` steps at the end of the run,
  each a turn of the role with a model call, counted in `rework_turns`, `run_steps` and
  `model_calls`; a run with no agent steps adds none. A reviewer that sends the task back, or a
  failed merge of a partitioned kind (`sim.rs:1902`, `:2267`), reworks it as for any worker.
  A process with neither keeps the chain unchanged.
- `result.json` reports `program_steps` for such a part beside `run_steps` (program and agent
  steps, the steps that take a turn, as today), `model_calls` and `person_steps`. A process part
  given runs, or a runtime whose `process` names a process, with neither `agent_steps` nor
  `person_steps` reports `program_steps` 0: its every step is a turn of the role. With
  `person_steps` alone, `agent_steps` reads as 0: the other steps are program steps.
- `agenticspec sim check` refuses (`setting_invalid`) a `process` that names a part whose block is
  not `process`, and `agent_steps` plus `person_steps` above `steps`.
- A run of a part whose process has person steps and that has no `question` link is refused by
  `sim run`, naming the part and the process.

## Scope

- `blocks/settings.yaml`: `process` on `runtime` (lines 111-122), inserted as the entry's last
  setting, after `route` (line 122); `agent_steps` and `person_steps` on `process` (lines 191-196).
- `crates/agenticspec-sim/src/sim.rs`: `PART_READS` (`:486-487`), the worker kinds (`:870-955`),
  `enum Step` (`:1210`), the steps of a run in `start_task` (`:1936-2050`), the `Step::Program`
  arm of `advance` (`:2089-2235`), the result (`:2975-2979`).
- `crates/agenticspec-sim/src/check.rs`: the two refusals, each in a new function after
  `question_default` (`:670-694`), called from `settings` beside `question_default` and
  `question_kind` (`:632-633`): `runtime_process` (a runtime's `process` names a part whose block
  is not `process`) and `process_step_kinds` (`agent_steps` plus `person_steps` above `steps`).
  Neither touches `beside` (`:737-765`).
- `crates/agenticspec-sim/tests/cases/process_steps.rs` (new, listed in `tests/cases/mod.rs`).
- `crates/agenticspec-docs/src/arch.rs`: the Runtimes bullet only (`:801-803`) of the string
  literal of "What the simulator models", and, through `task docs:generate`,
  `docs/architectures/index.md`, `docs/blocks/5-work/process.md`, `docs/blocks/8-place/runtime.md`.
- `website/static/catalog/*/sources.sha256`, rewritten by `task catalog:generate` (they digest
  `sim.rs`, `check.rs` and `blocks/settings.yaml`); every `result.json` keeps its bytes.
- `bundles/sources.sha256`, generated: rewritten by `task bundles:generate` (it digests every `.rs`
  under `crates/agenticspec-sim/src`, among them `sim.rs` and `check.rs`).
- `CHANGELOG.md`.

## Shared surfaces

`story:sim-model-part-price` edits `sim.rs` (`routes`, `:708-781`), `blocks/settings.yaml` (the
`model` entry), the same catalog digests and `bundles/sources.sha256`, and the same string literal
of `crates/agenticspec-docs/src/arch.rs`: it edits only the Models bullet (`:796-800`), this story
only the Runtimes bullet (`:801-803`); the two bullets are adjacent lines, so the second of the
two to merge rebases on the first. `story:durable-state-readers` edits the same `runtime` entry
of `blocks/settings.yaml` (lines 111-122) and `check.rs`: it inserts `state_readers` after
`state_writers` (line 117) and extends `beside` (`check.rs:737-765`); this story inserts `process`
after `route` (line 122) and adds two new functions after `question_default`, so the two
insertions are five lines apart and neither story edits the other's function.
`story:posting-rules` edits `blocks/settings.yaml`. The catalog digests and
`bundles/sources.sha256` are regenerated once after the merges.

## Not in this story

- A model budget per step. A run's spend cap exists (a runtime's `per_run_usd`, a budget part's
  `per_run_usd` through its grant, `sim.rs:846-868`); per-process budgets in the authority block
  (batch q, R142) are not read by the simulator. Home: `story:budget-reservations` (R142), which
  adds budgets per process and money reserved before a paid step to the authority block; a
  simulator that reads them is not planned.
- The process block declaring its steps: `agentic.process.Process` holds a process by identifier,
  name, version and digest only (`blocks/5-work/process.yaml:3-7`). None planned, because the
  block leaves a process's procedure to its source and to an external evaluator
  (`process.yaml:3-7`); the step counts are settings of the process part, which the simulator
  reads.
- A check of a scenario expectation's `process` key: it stays `not_simulated`
  (`crates/agenticspec-sim/src/scenario.rs:1527-1529`). The key names the process a task follows
  (`docs/scenarios.md:238`); a trace entry holds part, kind, task, subject and copy and no process
  (`Stamp`, `sim.rs:1714-1722`), and this story links a process to a runtime part, not to a task.
  None planned: no committed scenario document names a `process` (only the test of the key,
  `crates/agenticspec-sim/tests/cases/scenario.rs:226`), and R155 asks for the steps of a run,
  not for a check of the process a task follows.
- Nothing here is stated in ESS, so no ESS blocker applies.

## Acceptance

Architecture `FOLLOWS` in `process_steps.rs`: a principal `owner`; a schedule every hour and an
`on_schedule` trigger on it that wakes `daemon`; `daemon: {block: runtime, role: notify, process:
protocol}`; `protocol: {block: process, steps: 4, agent_steps: 1, person_steps: 1}`; a model part on
route `frontier`; links `daemon -> model` (`model_call`) and `daemon -> owner` (`question`). The
profile's `notify` role has `turn_seconds` 5 and names no step chain setting, so its chain passes
every step (`profile.rs:272-318` defaults); the owner answers in 60 s and `FOLLOWS` names no
`question_default_after`, so no question defaults, and every run ends within the 4 h horizon.

1. `agenticspec sim check` on `FOLLOWS`: no refusal.
2. A run of `FOLLOWS`: `per_part.daemon.tasks_started` is above 0 and equals `tasks_done`.
3. Same run: `per_part.daemon.program_steps` = 2 × `tasks_started`.
4. Same run: `per_part.daemon.model_calls` = `tasks_started`, and `per_part.model.calls` =
   `tasks_started`.
5. Same run: `per_part.daemon.person_steps` = `tasks_started`.
6. Same run: `per_part.daemon.run_steps` = 3 × `tasks_started`.
7. `FOLLOWS` without `process` on `daemon`: `run_steps` = `task_turns` of `notify` (1) ×
   `tasks_started`, and no `program_steps` key.
8. `FOLLOWS` with `process: model`: `sim check` refuses `setting_invalid` on part `daemon`.
9. `FOLLOWS` with `agent_steps: 3, person_steps: 2`: `sim check` refuses `setting_invalid` on part
   `protocol`.
10. `FOLLOWS` without the `daemon -> owner` link: the run is refused with an error naming `daemon`
    and `protocol`.
11. The process part of `PROCESS` (`tests/cases/fidelity.rs:120-133`) runs as before: test
    `a_trigger_wakes_a_process_part_that_runs_the_steps_of_its_program` (`fidelity.rs:393`) passes
    unchanged.
12. Same run of `PROCESS` (a process with neither `agent_steps` nor `person_steps`):
    `per_part.release.program_steps` is 0 (new test in `process_steps.rs`).
13. `FOLLOWS` with `protocol: {block: process, steps: 4, person_steps: 1}` (no `agent_steps`):
    `per_part.daemon.program_steps` = 3 × `tasks_started`, `model_calls` = 0, `person_steps` =
    `tasks_started` and `run_steps` = 3 × `tasks_started`.
14. `FOLLOWS` with `policies.question_default_after: 1s` (every question defaults: the owner
    answers in 60 s) and the `notify` role's `default_wrong: 1` and `rework_share: 1`:
    `per_part.daemon.wrong_assumptions` = `tasks_started`, `rework_turns` = `tasks_started`
    (round(1 × `agent_steps` 1) per run), `model_calls` = 2 × `tasks_started`, `run_steps` =
    4 × `tasks_started` and `program_steps` = 2 × `tasks_started`. With the `protocol` of item 13
    (no `agent_steps`) and the same defaults: `wrong_assumptions` = `tasks_started`,
    `rework_turns` 0 and `model_calls` 0.
15. `FOLLOWS` with `protocol: {block: process, steps: 4}` (neither `agent_steps` nor
    `person_steps`): `sim check` has no refusal; `per_part.daemon.program_steps` is 0,
    `run_steps` and `model_calls` = 4 × `tasks_started` (the process's `steps`, not `task_turns`
    of `notify`), and `person_steps` 0.
16. `PROCESS` with `release: {block: process, steps: 3, agent_steps: 1, role: notify, count: 4}`
    and a link `release -> model` (`model_call`): `per_part.release.program_steps` =
    2 × `tasks_started`, `model_calls` = `tasks_started` and `run_steps` = 3 × `tasks_started`.
17. Every committed `website/static/catalog/*/result.json` keeps its bytes: after
    `task catalog:generate`, `git diff --exit-code -- 'website/static/catalog/*/result.json'`
    exits 0; `task check:docs` passes after `task catalog:generate` and `task docs:generate`.
18. `task bundles:generate` rewrites `bundles/sources.sha256`, and `task check:bundles` passes.
    `task check` passes for the steps `test`, `check:bundles`, `check:docs` and `check:rust`. Each
    new test under 5 s.
19. The test step: no test over 60 s, the step within 120 s.

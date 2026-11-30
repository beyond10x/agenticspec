---
format: aep.planning-md/3
id: story:runs-open-refusals
kind: story
status: implemented
title: No install while runs on the runtime are open; runs ended by a forced stop are orphaned
relations:
- decomposes: epic:building-blocks
- informed_by: story:block-lifecycles
scope:
- confidence: cited
  path: blocks/9-composition/deployment.yaml
- confidence: cited
  path: blocks/ess-inputs.yaml
- confidence: inferred
  path: blocks/ports.json
- confidence: cited
  path: blocks/scenarios/deployment
- confidence: inferred
  path: docs/blocks/9-composition/deployment.md
- confidence: cited
  path: kpis/catalogue.yaml
- confidence: inferred
  path: ui/views
revision: 10
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T23:00:39Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-30T07:04:08Z", actor: "human:operator", revision: 9}
- {from: "active", to: "implemented", at: "2026-11-30T09:24:28Z", actor: "human:operator", revision: 10, decided_on: {"recorded":{"test_result":1}}}
---
## Problem

R146 (adopter's R11, G28): an adopter modelling an operations setup, read against main 658f9d7.
Installing a new revision while a run on that runtime is open must be refused, and runs ended by a
forced stop are `Orphaned`. Example: a daemon drains, a second stop signal ends the rest as
orphaned; no install while any run is live.

- `CancelReason` is `[Requested, Replaced, RolledBack]` (`blocks/9-composition/deployment.yaml:46-53`).
- `InstallRevision` reads no open run (`deployment.yaml:469-531`); its only refusal about the
  runtime is `runtime-has-active`, an Active installation (`:504-515`).
- `ArchitectureRun` names its installation, not its runtime (`deployment.yaml:119-165`), so no
  guard can find the runs of a runtime.

## Outcome

- `ArchitectureRun.runtime_id: agentic.shared.RuntimeId` (relation `references`
  `agentic.runtime.Runtime`, layer 8, below this block). `QueueRun` sets it in `queued` from its
  installation, `{related: {via: input.installation_id, field: runtime_id}}`, as it sets
  `revision_id`; no command changes it. The `ArchitectureRuns` view gains `runtime_id`. This story
  owns the field; `story:run-prestart-and-serial-key` edits the same entity and reads it nowhere.
- `InstallRevision` gains outcome `runs-open`, declared after `runtime-has-active` and before
  `installed`: a row-set guard over `ArchitectureRun` with
  `all: [runtime_id == input.runtime_id, any: [state == Queued, state == Running, state == Waiting]]`,
  `exists: true`, as `ReportDrained`'s `runs-not-ended` (`deployment.yaml:570-578`). New error
  `RunsOpen` (field `runtime_id`). With the installation still Active, `runtime-has-active`
  answers first; the new refusal is reached once the installation drains.
- `CancelReason` gains `Orphaned`: the runner ended the run by a forced stop. `CancelRun` takes it
  from Queued, Running or Waiting like the other reasons; no guard checks it.
- The block summary and the comment above `ArchitectureRun` (`deployment.yaml:116-118`) say that a
  runtime takes no install while a run on it is open.
- The existing scenarios install only with no open run on the runtime
  (`install-drain-roll-back.yaml` installs revision 2 after runs c1-c4 ended;
  `roll-back-keeps-one-active.yaml` and `install-refusals.yaml` queue no run before an install),
  so they pass unchanged.

## Scope

- `blocks/9-composition/deployment.yaml`: the field, relation, outcome, error, enum variant, view
  field and prose above.
- Authored scenarios under `blocks/scenarios/deployment`, listed in `blocks/ess-inputs.yaml`.
- `kpis/catalogue.yaml`: a KPI for `RunsOpen` where `scripts/check-kpis.sh` requires it.
- Generated files through `task docs:generate` (`docs/blocks/9-composition/deployment.md`,
  `blocks/ports.json`, `ui/views`).

## Shared surfaces

- `story:run-prestart-and-serial-key` adds fields to `ArchitectureRun`, inputs to `QueueRun`, a
  refusal to `StartRun` and fields to `ArchitectureRuns` in the same file; neither reads the
  other's work, so there is no edge; whichever lands second rebases. Its `run-names-its-origin`
  scenario ends its run and drains before it installs, so it passes with `RunsOpen` in place.
- `story:guard-readings-and-model-hold` depends on this story and reads `RunsOpen` on
  `InstallRevision`.
- `CancelReason.Orphaned` is the architecture run's; `story:run-step-terms` adds
  `RunEndCause.Orphaned` for an agent run (`agentic.work.Run`). Two entities, two records: a runner
  that orphans an architecture run ends its agent runs with that cause; no guard links them.

## Not in this story

- `StopInstance` refusing while a run is open. It is `agentic.runtime.StopInstance`
  (`blocks/8-place/runtime.yaml:449`), layer 8, and a guard reading `ArchitectureRun` (layer 9)
  would read upward, which `scripts/check-layers.sh` rule 1 refuses. The block has no layer-9
  command that stops a runtime's instances, and this story adds none.
- Refusing a `CancelRun` with `Orphaned` when the runtime was not force-stopped: the reason is
  recorded as the caller states it, as for the other reasons.
- The simulator modelling an orphaned run.

## Acceptance

ESS checks a scenario's views once, after its whole timeline. A step item below is that step's
outcome, error or event; a view item holds at the end of its scenario. Steps 1-6 of each scenario,
on 2026-12-01 from 09:00:00Z: `CreateArchitecture` `review-desk`; `AddPart` `owner`;
`CommitRevision` twice (revisions 1 and 2); `RegisterRuntime` `desk-runtime` (runtime T);
`InstallRevision` revision 1 on T with binding `sha256-binding-1`: `installed` (installation I1).

1. Scenario `no-install-while-runs-open` (steps from 10:00:00Z: 7 `QueueRun`
   `00000000-0000-4000-8000-0000000007c1` (run R) on I1, subject_key `review-1`; 8
   `InstallRevision` revision 2 on T, binding `sha256-binding-2`, replaces I1; 9
   `DrainInstallation` I1; 10 the same `InstallRevision`; 11 `StartRun` R; 12 `WaitRun` R reason
   `Answer`; 13 the same `InstallRevision`; 14 `ResumeRun` R; 15 the same `InstallRevision`; 16
   `FinishRun` R; 17 the same `InstallRevision`), step 8, I1 Active: refused
   `RuntimeHasActiveInstallation`.
2. Same scenario, step 10, R Queued: refused `RunsOpen`.
3. Same scenario, step 10: no `RevisionInstalled` event.
4. Same scenario, step 13, R Waiting: refused `RunsOpen`.
5. Same scenario, step 15, R Running: refused `RunsOpen`.
6. Same scenario, step 17, R Done: outcome `installed`.
7. At the end of `no-install-while-runs-open`: the `ArchitectureRuns` row of R has `runtime_id` T.
8. At the end of `no-install-while-runs-open`: the `InstallationsOfRuntime` view of T has the
   installation of step 17 with `state: Active`.
9. Scenario `drain-then-orphan` (steps from 10:00:00Z: 7 `QueueRun`
   `00000000-0000-4000-8000-0000000007d1` (O1) on I1; 8 `StartRun` O1; 9 `QueueRun`
   `00000000-0000-4000-8000-0000000007d2` (O2) on I1; 10 `StartRun` O2; 11 `WaitRun` O2 reason
   `Resource`; 12 `DrainInstallation` I1; 13 `ReportDrained` I1; 14 `CancelRun` O1 reason
   `Orphaned`; 15 `CancelRun` O2 reason `Orphaned`; 16 `ReportDrained` I1; 17 `InstallRevision`
   revision 2 on T, binding `sha256-binding-2`, replaces I1), step 13: refused `RunsNotEnded`.
10. Same scenario, step 14, O1 Running: outcome `cancelled`.
11. Same scenario, step 14: event `RunCancelled` with `reason: Orphaned`.
12. Same scenario, step 15, O2 Waiting: outcome `cancelled`.
13. Same scenario, step 16: outcome `drained`.
14. Same scenario, step 17: outcome `installed`.
15. At the end of `drain-then-orphan`: the `ArchitectureRuns` row of O1 has
    `cancelled_for: Orphaned`.
16. At the end of `drain-then-orphan`: the `ArchitectureRuns` row of O2 has
    `cancelled_for: Orphaned`.
17. `task check:blocks` passes (it runs `ess specify validate --path blocks --strict-requires`),
    with `install-drain-roll-back`, `roll-back-keeps-one-active` and `install-refusals` unchanged.
18. The test step: no test over 60 s, the step within 120 s.

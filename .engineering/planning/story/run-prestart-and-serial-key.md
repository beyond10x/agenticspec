---
format: aep.planning-md/3
id: story:run-prestart-and-serial-key
kind: story
status: implemented
title: 'A run before it starts: requester, process, workspace, firing, and one live run per serial key'
relations:
- decomposes: epic:building-blocks
- informed_by: story:deployment-domain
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
revision: 11
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T23:00:39Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-30T07:04:08Z", actor: "human:operator", revision: 10}
- {from: "active", to: "implemented", at: "2026-11-30T09:24:29Z", actor: "human:operator", revision: 11, decided_on: {"recorded":{"test_result":1}}}
---
## Problem

R145 (adopter's R10, G24, G25, G27): an adopter modelling an operations setup, read against main
658f9d7. A run that waits before it starts says on what; it names its requester and process, its
pinned copy of protocol and settings, its workspace and the firing that started it; one live run
per serial key across every submitter. Example: a click and a scheduled sweep both submit a merge
for change C at head H; the second's start is refused while the first holds the key, and it starts
once the first has ended.

- Pre-start is one state `Queued` (`blocks/9-composition/deployment.yaml:155-157`); a run waits
  only from `Running` (`wait`, `:166`), with a `WaitReason` carried by the event (`:40-44`).
- `ArchitectureRun` names no requester, process, workspace or firing (`deployment.yaml:119-165`).
- `StartRun` refuses no second live run of a key (`deployment.yaml:708-735`).

## Outcome

- `ArchitectureRun` gains, each an optional input of `QueueRun` set in `queued` and a field of the
  `ArchitectureRuns` view:
  - `requested_by: Optional<agentic.shared.PrincipalId>` (relation `references`
    `agentic.principal.Principal`);
  - `process_id: Optional<agentic.shared.ProcessId>` (relation to `agentic.process.Process`);
  - `workspace_id: Optional<agentic.shared.WorkspaceId>` (relation to `agentic.workspace.Workspace`);
  - `firing_id: Optional<agentic.shared.FiringId>` (relation to `agentic.trigger.Firing`): the run
    names the firing that started it. The edge runs from layer 9 down to layer 7; the trigger block
    is not changed (`Firing.run_id` stays an agent run's `work.RunId`);
  - `serial_key: Optional<String>`.

  They are recorded as the caller names them, as `subject_key` is: no existence refusal.
- The pinned copy needs no new field. The protocol and settings a run is pinned to are
  `revision_id` and `binding`, read from the installation when it is queued (`QueueRun`,
  `deployment.yaml:686-705`), and `process_id`: a process identifier names one published version,
  and a changed procedure is a new identifier (`blocks/5-work/process.yaml`,
  `ProcessAlreadyPublished`). No command changes any of the three.
- `serial_key` is not `subject_key`, because the adopter's need differs in two ways:
  - `subject_key` says what a run is for, so its runs can be found (`RunsOfSubject`); runs of one
    subject may overlap today, as a trigger's subject policy `Another` allows
    (`blocks/7-collaboration/trigger.yaml:204-208`). Making it exclusive would refuse those runs.
  - The serial key is shared by submitters whose subjects differ (a click's and a sweep's), and
    absent it serialises nothing.
- `StartRun` gains outcome `key-held`, declared after `installation-not-active` and before
  `started`: a row-set guard over `ArchitectureRun` with
  `all: [defined(serial_key), serial_key == subject.serial_key, run_id != subject.run_id,
  any: [state == Running, state == Waiting]]`, `exists: true` (the `subject.<field>` form of
  `blocks/7-collaboration/channel.yaml:1398-1406`). New error `KeyHeld` (field `run_id`, from the
  input). A row-set outcome cannot carry a field of the subject (ESS-COMMAND-001), and `StartRun`
  has no key input, so the error names no key; the key is on the run's row. The refused run stays
  `Queued`.
- A run without a key must start: the existing scenarios start runs that carry none
  (`install-drain-roll-back.yaml`). For an absent `subject.serial_key` the comparison is Unknown and
  the interpreter marks the scenario unsupported, so the `key-held` branch is also guarded by
  `defined(serial_key)` of the subject, which is false, never Unknown, for a run without a key.
  Taken: `defined(subject.serial_key)` as the first term of the `where`; if ESS 0.99.22 refuses
  that term, `when_subject: {predicate: defined(serial_key)}` on the same outcome (a bare
  `when_subject: defined(serial_key)` string is refused). The implementor
  measures which form ESS accepts before writing the scenarios.
- What a queued run waits on is told by `KeyHeld` and the run's `Queued` state, not by a
  `WaitReason`: `WaitReason` is unchanged.

## Scope

- `blocks/9-composition/deployment.yaml`: the fields, relations, inputs, outcome, error and view
  fields above.
- Authored scenarios under `blocks/scenarios/deployment`, listed in `blocks/ess-inputs.yaml`.
- `kpis/catalogue.yaml`: a KPI for `KeyHeld` where `scripts/check-kpis.sh` requires it.
- Generated files through `task docs:generate` (`docs/blocks/9-composition/deployment.md`,
  `blocks/ports.json`, `ui/views`).

## Shared surfaces

- `story:runs-open-refusals` adds `ArchitectureRun.runtime_id`, a refusal of `InstallRevision` and
  a field of `ArchitectureRuns` in the same file. This story reads none of it, so there is no
  edge; whichever lands second rebases. `run-names-its-origin` ends its run and drains its
  installation before it installs, so it passes with or without that story's `RunsOpen`.
- `story:block-remainders` M28 refuses a second firing of one trigger for a subject key
  (`trigger.yaml`); `serial_key` serialises architecture runs across every submitter. This story
  does not touch `trigger.yaml`.

## Not in this story

- `WaitReason.Key`: a queued run cannot wait, since `wait` moves only from `Running`
  (`deployment.yaml:166`); the carrier is `KeyHeld` with the run left `Queued`.
- `WaitReason.Route`: the deployment block picks no route before a run starts, and a queued run has
  no carrier for it. Dropped; an agent run's route is `agentic.work.Run.route_id`.
- A firing naming its architecture run: layer 7 would read layer 9 (`scripts/check-layers.sh`
  rule 1). The run names the firing instead.
- Existence refusals for `requested_by`, `process_id`, `workspace_id` and `firing_id`.
- Which of several queued runs of one key starts first: the runner's order.

## Acceptance

ESS checks a scenario's views once, after its whole timeline. A step item below is that step's
outcome, error or event; a view item holds at the end of its scenario. Steps 1-6 of each scenario,
on 2026-12-01 from 09:00:00Z: `CreateArchitecture` `review-desk`; `AddPart` `owner`;
`CommitRevision` twice (revisions 1 and 2); `RegisterRuntime` `desk-runtime` (runtime T);
`InstallRevision` revision 1 on T with binding `sha256-binding-1`: `installed` (installation I1).
K is the serial key `merge:change-c:head-h`, L the serial key `merge:change-d:head-h`. Every run
in these scenarios carries a key, except D in `keyless-run-starts`.

1. Scenario `serial-key-waits` (steps from 10:00:00Z: 7 `QueueRun`
   `00000000-0000-4000-8000-0000000008a1` (A) on I1, serial_key K, subject_key `click-1`; 8
   `StartRun` A; 9 `QueueRun` `00000000-0000-4000-8000-0000000008a2` (B) on I1, serial_key K,
   subject_key `sweep-1`; 10 `StartRun` B; 11 `StartRun` A; 12 `QueueRun`
   `00000000-0000-4000-8000-0000000008a3` (C) on I1, serial_key L; 13 `StartRun` C; 14
   `WaitRun` A reason `Answer`; 15 `StartRun` B; 16 `ResumeRun` A; 17 `FinishRun` A; 18 `StartRun`
   B), step 10, A Running: refused `KeyHeld`.
2. Same scenario, step 10: the `KeyHeld` error has `run_id: 00000000-0000-4000-8000-0000000008a2`.
3. Same scenario, step 11, A Running: refused `RunStateConflict`; A's own key does not hold A.
4. Same scenario, step 13, C with key L beside A with key K: outcome `started`.
5. Same scenario, step 15, A Waiting: refused `KeyHeld`.
6. Same scenario, step 18, A Done: outcome `started`.
7. At the end of `serial-key-waits`: the `ArchitectureRuns` row of B has `state: Running`.
8. At the end of `serial-key-waits`: the `ArchitectureRuns` row of B has
   `serial_key: merge:change-c:head-h`.
9. Scenario `run-names-its-origin` (steps from 10:00:00Z: 7 `QueueRun`
   `00000000-0000-4000-8000-0000000008b1` (X) on I1, serial_key `origin-x`, requested_by
   `00000000-0000-4000-8000-0000000008d1`, process_id `00000000-0000-4000-8000-0000000008c1`,
   workspace_id `00000000-0000-4000-8000-0000000008e1`, firing_id
   `00000000-0000-4000-8000-0000000008f1`; 8 `StartRun` X; 9 `FinishRun` X; 10
   `DrainInstallation` I1; 11 `InstallRevision` revision 2 on T, binding `sha256-binding-2`,
   replaces I1), step 11: outcome `installed`.
10. At the end of `run-names-its-origin`: the `ArchitectureRuns` row of X has `revision_id`
    revision 1.
11. At the end of `run-names-its-origin`: the row of X has `binding: sha256-binding-1`.
12. At the end of `run-names-its-origin`: the row of X has
    `requested_by: 00000000-0000-4000-8000-0000000008d1`.
13. At the end of `run-names-its-origin`: the row of X has
    `process_id: 00000000-0000-4000-8000-0000000008c1`.
14. At the end of `run-names-its-origin`: the row of X has
    `workspace_id: 00000000-0000-4000-8000-0000000008e1`.
15. At the end of `run-names-its-origin`: the row of X has
    `firing_id: 00000000-0000-4000-8000-0000000008f1`.
16. Scenario `install-drain-roll-back` (unchanged; its runs carry no serial key), step at
    2026-11-27T10:00:02Z (`StartRun` `00000000-0000-4000-8000-0000000006c1`): outcome `started`,
    and the scenario is run, not marked unsupported.
17. Scenario `keyless-run-starts` (steps from 10:00:00Z: 7 `QueueRun`
    `00000000-0000-4000-8000-0000000008a4` (A2) on I1, serial_key K; 8 `StartRun` A2; 9 `QueueRun`
    `00000000-0000-4000-8000-0000000008a5` (D) on I1 without serial_key; 10 `StartRun` D), step 10,
    A2 Running with key K, D without a key: outcome `started`; the `defined(subject.serial_key)`
    guard keeps `key-held` from answering, and the scenario is run, not marked unsupported.
18. `task check:blocks` passes (it runs `ess specify validate --path blocks --strict-requires`),
    with the existing deployment scenarios unchanged.
19. The test step: no test over 60 s, the step within 120 s.

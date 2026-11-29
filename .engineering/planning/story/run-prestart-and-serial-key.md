---
format: aep.planning-md/3
id: story:run-prestart-and-serial-key
kind: story
status: proposed
title: 'A run before it starts: wait reason, pin, workspace, one live run per serial key'
relations:
- decomposes: epic:building-blocks
- informed_by: story:deployment-domain
scope:
- confidence: cited
  path: blocks/7-collaboration/trigger.yaml
- confidence: cited
  path: blocks/9-composition/deployment.yaml
- confidence: cited
  path: blocks/scenarios/deployment
revision: 3
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T23:00:39Z", actor: "human:operator", revision: 2}
---
## Problem

R145 (adopter's R10, G24, G25, G27): an adopter modelling an operations setup, read against main
658f9d7. A run that waits before it starts says on what (its key, its route); it names its
requester and process, its pinned copy of protocol and settings, and its workspace; one live run
per serial key across every submitter. Example: a click and a scheduled sweep both submit a merge
for change C at head H; the second waits behind the first (`WaitingOnKey`), then runs.

- Pre-start is one state `Queued` (`blocks/9-composition/deployment.yaml:155-157`).
- `WaitReason` has no key or route (`deployment.yaml:40-42`).
- `ArchitectureRun` has no pin or workspace, and `QueueRun` refuses no second live run of a
  `subject_key` (`deployment.yaml:661-686`).

## Outcome

- `WaitReason` gains `Key`, `Route`.
- `ArchitectureRun` gains `requested_by`, `process_id`, `pin: {protocol_revision, copy_digest}`,
  `workspace_id`, `serial_key`.
- `StartRun` refuses while another run with the same `serial_key` is Running or Waiting
  (`KeyHeld`).
- A trigger firing may name an `ArchitectureRun`.

## Acceptance

- Scenario `serial-key-waits`: run A key K Running; run B key K queued; `StartRun B`: refused
  `KeyHeld`; A ends; `StartRun B`: started.
- Scenario `pinned-copy`: a run queued with pin P keeps P after a new installation.
- `ess specify validate --path blocks --strict-requires` and `task check:blocks` pass.

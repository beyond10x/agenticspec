---
format: aep.planning-md/3
id: story:harden-deployment
kind: story
status: implemented
title: The deployment block refuses what its design forbids, by name
relations:
- decomposes: epic:building-blocks
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T05:11:59Z", actor: "human:operator", revision: 2, decided_on: {"recorded":{"test_result":1}}}
- {from: "proposed", to: "active", at: "2026-11-29T05:11:59Z", actor: "human:operator", revision: 3, decided_on: {"recorded":{"test_result":1}}}
- {from: "active", to: "implemented", at: "2026-11-29T05:11:59Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

The deployment block refuses with named errors what its design forbids. Common part:
`hardening-common.md` beside this file.

## Scope (findings to close), all in `blocks/9-composition/deployment.yaml`

- ReportDeploymentRunning, ReportDeploymentDegraded and ReportDeploymentFailed declare
  `wrong_state` with a named error.
- `promoted_from` is read by no guard: a promotion must not change revision or contract digest
  (`design/deployment.md:304-309`); add the guard and its refusal.
- RecordUnit refuses replicas on a Job or Scheduled unit and replicas < 1 (`design/deployment.md:187`).
- ObserveUnit: the design routes unit health through `agentic.runtime.Host`
  (`design/deployment.md:294`, `design/lifecycle.md:67`); let that actor issue it (keep Target if the
  design keeps it).
- CancelReason Replaced cites a trigger Replace policy that does not exist (ConcurrencyPolicy is
  Skip, Queue, Parallel; trigger.yaml has a subject policy with Replace — check which it means and
  fix the text or the variant).

## Acceptance

Each finding has a scenario that failed first (or validate refusing the missing outcome) and passes;
`task check` green; the bundle and ports diffs named.

## Not in scope

architecture.yaml (another story).

## Delivered

In batch 10 (integration/2026-11-29-d, PR #53, merge 7e9c076). 

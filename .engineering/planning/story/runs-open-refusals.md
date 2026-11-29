---
format: aep.planning-md/3
id: story:runs-open-refusals
kind: story
status: proposed
title: No install or stop while runs are open; runs ended by a forced stop are orphaned
relations:
- decomposes: epic:building-blocks
- informed_by: story:block-lifecycles
scope:
- confidence: cited
  path: blocks/9-composition/deployment.yaml
- confidence: cited
  path: blocks/scenarios/deployment
revision: 3
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T23:00:39Z", actor: "human:operator", revision: 2}
---
## Problem

R146 (adopter's R11, G28): an adopter modelling an operations setup, read against main 658f9d7.
Installing a new revision or stopping an instance while a run on that runtime is open must be
refused, and runs ended by a forced stop are `Orphaned`. Example: a daemon drains, a second stop
signal ends the rest as orphaned; no install while any run is live.

- `CancelReason` is `[Requested, Replaced, RolledBack]` (`blocks/9-composition/deployment.yaml:46-48`).
- `InstallRevision` reads no open run (`deployment.yaml:479-500`).

## Outcome

- `CancelReason.Orphaned`.
- `InstallRevision` and `StopInstance` refuse while a run on the runtime is Queued, Running or
  Waiting (`RunsOpen`).

## Acceptance

- Scenario `no-install-while-running`: run R Running on runtime T; `InstallRevision` on T: refused
  `RunsOpen`; R ends; install: `installed`.
- Scenario `orphaned`: `CancelRun` with reason Orphaned: cancelled.
- `ess specify validate --path blocks --strict-requires` and `task check:blocks` pass.

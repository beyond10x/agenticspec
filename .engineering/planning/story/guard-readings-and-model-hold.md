---
format: aep.planning-md/3
id: story:guard-readings-and-model-hold
kind: story
status: proposed
title: An unreadable guard reading refuses; a model hold skips model steps
relations:
- decomposes: epic:building-blocks
- depends_on: story:runs-open-refusals
scope:
- confidence: cited
  path: blocks/0-foundation/shared.yaml
- confidence: cited
  path: blocks/5-work/work.yaml
- confidence: cited
  path: blocks/9-composition/deployment.yaml
- confidence: cited
  path: blocks/scenarios/deployment
- confidence: cited
  path: blocks/scenarios/work
revision: 3
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T23:00:41Z", actor: "human:operator", revision: 2}
---
## Problem

R150 (adopter's R15, G31, G32): an adopter modelling an operations setup, read against main
658f9d7. A guard reading another system can answer yes, no or unreadable, and unreadable refuses; a
hold can let runs go on with their model steps skipped, and lifting it does not reopen a terminal
budget. Example: "is a run live" unreadable means install refuses; while a model hold stands, an
investigation runs with its judge step off. `RecordUnreadableResult`
(`blocks/4-agent/harness.yaml:1248`) and `RecordUnreadableAnswer`
(`blocks/7-collaboration/question.yaml:382`) exist and no guard reads them; no hold entity exists.

The first scenario reads the `RunsOpen` guard of `story:runs-open-refusals`.

## Outcome

- Enum `ReadAnswer [Yes, No, Unreadable]`.
- Entity `GuardReading (guard, subject, answer, read_at)` that a guarded command reads, refusing on
  `Unreadable`.
- Entity `ModelHold (process, action, standing)`; starting a model step under a standing hold
  answers `skipped` instead of starting it. Lifting a hold does not reopen an exhausted budget.

## Acceptance

- Scenario `unreadable-refuses`: a reading Unreadable for "runs open"; `InstallRevision`: refused.
- Scenario `hold-skips-model-step`: a hold standing; a model step: `Skipped`; a program step: runs.
- `ess specify validate --path blocks --strict-requires` and `task check:blocks` pass.

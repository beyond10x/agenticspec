---
format: aep.planning-md/3
id: story:sweep-items
kind: story
status: proposed
title: 'A sweep: one firing plans many items, each started, fixed or skipped with a reason'
relations:
- decomposes: epic:building-blocks
- informed_by: story:trigger-dry-run
scope:
- confidence: cited
  path: blocks/7-collaboration/trigger.yaml
- confidence: cited
  path: blocks/scenarios/trigger
revision: 3
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T23:00:42Z", actor: "human:operator", revision: 2}
---
## Problem

R152 (adopter's R17, G30): an adopter modelling an operations setup, read against main 658f9d7.
One schedule firing plans many items, each started, fixed or skipped with its reason. Example:
every 10 minutes one sweep over open change requests: merge (one run per head), fix (one run per
failed pipeline) or skip with a reason. A firing names one run
(`blocks/7-collaboration/trigger.yaml`); no sweep item exists.

`story:trigger-dry-run` lists the firings a trigger would make without starting any; this story
records what one firing planned and did per item.

## Outcome

- Entity `SweepItem (firing, subject_key, plan: [Start, Fix, Skip], run_id: Optional, reason:
  Optional<Text>)`.
- Command `RecordSweepItem`; a Skip without a reason is refused.

## Acceptance

- Scenario `sweep-three-items`: one firing, three items (Start with a run, Fix with a run, Skip
  with a reason): three rows under the firing; a Skip without a reason: refused.
- `ess specify validate --path blocks --strict-requires` and `task check:blocks` pass.

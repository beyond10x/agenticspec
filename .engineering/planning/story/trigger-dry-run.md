---
format: aep.planning-md/3
id: story:trigger-dry-run
kind: story
status: implemented
title: A trigger lists the firings it would make without starting any
relations:
- decomposes: epic:building-blocks
scope:
- confidence: cited
  path: blocks/7-collaboration/trigger.yaml
- confidence: cited
  path: blocks/scenarios/trigger
- confidence: cited
  path: crates/agenticspec-sim/src
revision: 7
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T22:53:01Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-30T06:10:50Z", actor: "human:operator", revision: 6}
- {from: "active", to: "implemented", at: "2026-11-30T06:10:51Z", actor: "human:operator", revision: 7, decided_on: {"recorded":{"test_result":1}}}
---
## Problem

R131 (an adopter designing an architecture on main 658f9d7): a trigger has no dry run. An operator
who adds or changes a trigger rule ("entities in state X and condition Y run protocol Z") cannot
see which firings it would make before it starts any.

## Outcome

The trigger block has a dry run: given the trigger and the current state, it lists the firings the
trigger would make (subject, reaction, target) and starts none. The simulator and the studio show
that list.

## Acceptance

Authored scenarios: a dry run lists two firings for two matching entities and the store holds no
run afterwards; a trigger whose condition holds for none lists none.

---
format: aep.planning-md/3
id: story:harden-architecture
kind: story
status: implemented
title: The architecture block holds the rules the design and the simulator hold
relations:
- decomposes: epic:building-blocks
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T05:11:59Z", actor: "human:operator", revision: 2, decided_on: {"recorded":{"test_result":1}}}
- {from: "proposed", to: "active", at: "2026-11-29T05:11:59Z", actor: "human:operator", revision: 3, decided_on: {"recorded":{"test_result":1}}}
- {from: "active", to: "implemented", at: "2026-11-29T05:11:59Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

The architecture block holds the rules the design and the simulator hold. Common part:
`hardening-common.md` beside this file.

## Scope (findings to close)

- `blocks/9-composition/architecture.yaml`:
  - a border part set before the first principal part commits with no principal reaching it
    (introduced): CommitRevision refuses `not-reached-by-principal` (take
    `border-before-principal.yaml`);
  - `trigger-target-not-agent` refuses a trigger link to a Runtime or Process part, which the design
    and `sim check` allow: follow them (take `trigger-to-runtime.yaml`);
  - the dead `missing-part` branches of SetSwarm and SetBorder: delete;
  - the stale UNMAPPED note at about line 450;
  - D-AUD = A: AddIngress accepts an audience that is a Part or a reserved implied audience
    (`control.operator`, `control.monitor`), with a scenario for each and a refusal for any other
    name that is no Part.
- `blocks/1-principals/principal.yaml`: no actor of the block may issue RegisterPrincipal or
  RetirePrincipal; give the commands an actor the design names (or say why none), so the block's
  own suite has scenarios for them.
- `sim check` parity: if a rule changes in the block, `crates/agenticspec-sim` check must agree (the
  sim-check-block-parity tests).

## Acceptance

Each finding has a scenario that failed first and passes; `task check` green.

## Not in scope

deployment.yaml, trigger.yaml (parallel stories).

## Delivered

In batch 10 (integration/2026-11-29-d, PR #53, merge 7e9c076). SetBorder keeps missing-part: ESS 0.99.2 refuses the block without it (ESS-COMMAND-005).

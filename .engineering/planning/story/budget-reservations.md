---
format: aep.planning-md/3
id: story:budget-reservations
kind: story
status: proposed
title: Budgets per process, nested budgets, reservations and recorded overruns
relations:
- decomposes: epic:building-blocks
- informed_by: story:block-remainders
- informed_by: story:spend-caps-run-agent
scope:
- confidence: cited
  path: blocks/6-governance/authority.yaml
- confidence: cited
  path: blocks/scenarios/authority
revision: 3
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T23:00:38Z", actor: "human:operator", revision: 2}
---
## Problem

R142 (adopter's R7, G3, G26): an adopter modelling an operations setup, read against main 658f9d7.
Daily and monthly caps need a stated reset, model calls need a cap, each process its own cap, a
child cap sits under a parent, money is reserved before a paid step and money that overran a cap
is recorded. Example: a model route has a 30-a-day wake cap that resets at 00:00 UTC and 500 a
month; each protocol has its own cap; a step reserves 0.50 before it runs and books 0.62 after; a
call admitted with 1 left costs 10.

- Window reset is UNMAPPED (`blocks/6-governance/authority.yaml:40-42`).
- `BudgetResource` has no model calls (`authority.yaml:44-46`).
- `BudgetOwnerKind` has no process (`authority.yaml:25-27`).
- `RecordSpend` cannot compare a sum (`authority.yaml:559-563`).

`story:block-remainders` M20 takes the window start, the reset and a model-call resource;
`story:spend-caps-run-agent` takes caps per run and per agent. This story takes the rest.

## Outcome

- `BudgetWindow` terms gain `timezone`, beside the start M20 adds.
- `BudgetOwnerKind.Process`; `Budget.parent: Optional<BudgetId>` and `enforced_by:
  Optional<Name>`.
- Entity `Reservation` (budget, call, reserved, booked, `basis: [Measured, Reservation]`,
  released_at).
- `RecordSpend` records a total past the limit as an overrun and exhausts the budget instead of
  refusing.

Blocked in part by an ESS limit: a guard over a sum (the overrun of `RecordSpend`, G26); routed to
ESS by the owner's operator.

## Acceptance

- Scenario `overrun-recorded`: budget 10, spent 9, `RecordSpend` total 12: `overran`, budget
  `Exhausted`, spent 12.
- Scenario `reservation-released`: reserve 0.5, book 0.62 measured: reservation released, spent
  0.62, basis Measured.
- `ess specify validate --path blocks --strict-requires` and `task check:blocks` pass.

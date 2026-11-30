---
format: aep.planning-md/3
id: story:budget-reservations
kind: story
status: proposed
title: Budgets per process, nested budgets, reservations and recorded overruns
relations:
- decomposes: epic:building-blocks
- informed_by: story:spend-caps-run-agent
- depends_on: story:block-remainders
scope:
- confidence: cited
  path: blocks/0-foundation/shared.yaml
- confidence: cited
  path: blocks/6-governance/authority.yaml
- confidence: cited
  path: blocks/ess-inputs.yaml
- confidence: inferred
  path: blocks/ports.json
- confidence: cited
  path: blocks/scenarios/authority
- confidence: inferred
  path: docs/blocks/6-governance/authority.md
- confidence: inferred
  path: ui/views
revision: 6
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T23:00:38Z", actor: "human:operator", revision: 2}
---
## Problem

R142 (adopter's R7, G3, G26): an adopter modelling an operations setup, read against main 658f9d7.
Daily and monthly caps need a stated reset, model calls need a cap, each process its own cap, a
child cap sits under a parent, money is reserved before a paid step and money that overran a cap
is recorded. Example: a model route has a 30-a-day wake cap that resets at 00:00 UTC and 500 a
month; each protocol has its own cap; a step reserves 0.50 USD before it runs and books 0.62 USD
after; a call admitted with 1 left costs 10.

- The timezone of a day is not stated (UNMAPPED, `blocks/6-governance/authority.yaml:40-42`).
- `BudgetOwnerKind` has no process (`authority.yaml:25-27`).
- A budget names no parent and no enforcer (`agentic.authority.Budget`, `authority.yaml:117-152`).
- No entity holds money reserved before a paid step.
- `RecordSpend` refuses a total past the limit (`over-limit`, `authority.yaml:578-584`), so a cost
  already paid past the cap leaves no record.

`story:block-remainders` M20 takes the window start, the reset and a model-call resource; this
story depends on it. `story:spend-caps-run-agent` takes caps per run and per agent. This story
takes the rest.

## Outcome

- `Budget.timezone: Optional<String>`, an IANA zone name; absent reads as UTC. `BudgetWindow` stays
  an enum: the timezone is a field of the budget, beside the window start M20 adds. `OpenBudget`
  takes it.
- `BudgetOwnerKind.Process`; its `owner_id` is a `ProcessId`.
- `Budget.parent: Optional<BudgetId>` and `Budget.enforced_by: Optional<Name>` (the part that holds
  the cap, such as a gateway), both taken by `OpenBudget`. `OpenBudget` refuses a child whose
  `limit` is above its parent's (`child-over-parent`, error `ChildOverParent`; a related-row guard
  `limit < input.limit` on the parent).
- New command `RecordOverrun` (actor `Meter`): the meter reports a total past the limit of an
  `Open` budget, for a cost already paid. Outcome `overran`: the budget moves to `Exhausted`,
  `Budget.overrun_total: Optional<Integer>` takes the reported total, and event `BudgetOverran`
  (budget_id, spent_total, at) is emitted. `spent` keeps the last total within the limit, so the
  invariant `spent <= limit` (`authority.yaml:141`) holds unchanged. A total not past the limit is
  refused (`no-overrun`, error `NoOverrun`). `RecordSpend` is unchanged: it still refuses a total
  past the limit before a call is admitted.
- Entity `Reservation` (identity `agentic.shared.ReservationId`; budget_id, step: String,
  reserved: Integer, booked: Optional<Integer>, basis: Optional<SpendBasis>, reserved_at,
  ended_at: Optional<Timestamp>), enum `SpendBasis [Measured, Reservation]`, lifecycle `Reserved`
  to `Booked` or `Released`. Amounts are Integer in the budget's unit (Money: micro-USD,
  `authority.yaml:44-51`). Commands, actor `Meter`:
  - `ReserveSpend` (budget_id, step, amount, at): outcome `reserved`, event `SpendReserved`
    (reservation_id, budget_id, reserved, at);
  - `BookReservation` (reservation_id, booked, basis, at): outcome `booked`, event
    `ReservationBooked`; the meter's `RecordSpend` still records the budget's total;
  - `ReleaseReservation` (reservation_id, at): the step did not run; outcome `released`, event
    `ReservationReleased`;
  - a book or release of a reservation not `Reserved`: `wrong-state`, error
    `ReservationStateConflict`.
- View `Budgets` gains `timezone`, `parent`, `enforced_by`, `overrun_total`; new view
  `Reservations`.
- Every guard compares a field with an input or a constant; no guard adds two stored values.

## Scope

- `blocks/6-governance/authority.yaml`: the types, fields, commands, errors, events and views
  above; the UNMAPPED note at `:40-42` loses its timezone part.
- `blocks/0-foundation/shared.yaml`: `ReservationId`.
- Authored scenarios under `blocks/scenarios/authority`, listed in `blocks/ess-inputs.yaml`.
- Generated files through `task docs:generate` (`docs/blocks/6-governance/authority.md`,
  `blocks/ports.json`, `ui/views`).

## Shared surfaces

`blocks/6-governance/authority.yaml` and `blocks/0-foundation/shared.yaml` are also in the scope
of the active `story:block-remainders`, `story:standing-grants` and `story:governance-types`.
This story reads the work of `story:block-remainders` (M20: the window start the timezone sits
beside, the reset, the model-call resource) and depends on it. It reads nothing of
`story:standing-grants` (grants) or `story:governance-types` (approvers, issuers, decisions), so
there is no edge; whichever lands second rebases.

## Not in this story

- The reset at 00:00 UTC, the window start and a model-call resource for the 30-a-day and
  500-a-month caps: `story:block-remainders` M20. This story adds only the timezone the reset reads.
- Caps per run and per agent: `story:spend-caps-run-agent`.
- Blocked by an ESS limit (`ess-blocker:guard-arithmetic`): refusing a reservation past the
  headroom (spent plus open reservations plus the amount over the limit); counting a child's
  spend in its parent's `spent`; refusing child limits whose sum passes the parent's.
- Checking that `timezone` names a real IANA zone; the meter that reads it.

## Acceptance

1. Scenario `budget-terms`, step 1: `OpenBudget` with `owner_kind: Process`, `window: Day`,
   `timezone: Europe/Berlin`, `enforced_by: gateway-a`: outcome `opened`; event `BudgetOpened`
   carries `owner_kind: Process`.
2. Same step: the `Budgets` row has `timezone: Europe/Berlin`.
3. Same step: the `Budgets` row has `enforced_by: gateway-a`.
4. Scenario `budget-under-parent`, step 2: parent P (Money, Month, limit 10000000); `OpenBudget`
   with `parent: P`, `limit: 3000000`: outcome `opened`, and the `Budgets` row has `parent: P`.
5. Same scenario, step 3: `OpenBudget` with `parent: P`, `limit: 12000000`: refused
   `ChildOverParent`; no `BudgetOpened`.
6. Scenario `overrun-recorded`, step 2: budget Tokens, Total, limit 10, `RecordSpend`
   `spent_total: 9` recorded; `RecordOverrun` with `spent_total: 10`: refused `NoOverrun`.
7. Same scenario, step 3: `RecordOverrun` with `spent_total: 19` (admitted with 1 left, cost 10):
   outcome `overran`, event `BudgetOverran` with `spent_total: 19`.
8. After step 3: the `Budgets` row has `state: Exhausted`.
9. After step 3: the `Budgets` row has `overrun_total: 19`.
10. After step 3: the `Budgets` row has `spent: 9`.
11. Scenario `reservation-booked`, step 2: budget Money, limit 10000000; `ReserveSpend` with
    `amount: 500000`: outcome `reserved`, event `SpendReserved` with `reserved: 500000`.
12. Same scenario, step 3: `BookReservation` with `booked: 620000`, `basis: Measured`: outcome
    `booked`, event `ReservationBooked`.
13. After step 3: the `Reservations` row has `booked: 620000`.
14. After step 3: the `Reservations` row has `basis: Measured`.
15. After step 3: the `Reservations` row has `state: Booked`.
16. Scenario `reservation-released`, step 3: a reservation of 500000; `ReleaseReservation`:
    outcome `released`, and the `Reservations` row has `state: Released`.
17. Same scenario, step 4: `BookReservation` on the released reservation: refused
    `ReservationStateConflict`.
18. `task check:blocks` passes (it runs `ess specify validate --path blocks --strict-requires`).
19. The test step: no test over 60 s, the step within 120 s.

---
format: aep.planning-md/3
id: ess-blocker:guard-arithmetic
kind: ess-blocker
status: open
title: ESS guards add no two stored values, sum no rows and compare no now with a stored time plus a stored integer
relations:
- blocks: story:budget-reservations
- blocks: story:claim-units-and-wait
- blocks: story:presence-and-control-acts
revision: 3
---
## What is blocked

An ESS guard compares a field with a field, or with one constant offset. It adds no two stored
values, sums no rows, and compares no `now` with a stored timestamp plus a stored integer; an
`{expr: ...}` value reads the input and the addressed row only, and the `sets:` of an `affects:`
row take none (ESS-COMMAND-009). The blocks note it at `blocks/6-governance/authority.yaml:559-563`,
`blocks/8-place/resource.yaml:77-80` and `blocks/4-agent/harness.yaml:30-32`.

Stories it stops, in part:

- `story:budget-reservations` (R142):
  - refusing a reservation past the budget's headroom (`spent` plus the open reservations plus the
    amount over `limit`);
  - counting a child budget's spend in its parent's `spent`, and refusing child limits whose sum
    passes the parent's limit.
- `story:claim-units-and-wait` (R143):
  - checking that a claim's `wait_until` is its `queued_at` plus the wait limit the claimant asked
    for; the claimant sets the deadline, as the pool sets `held_until` today;
  - the tie `held + free == capacity` of a pool, a sum of two stored values: no invariant or guard
    states it; each command that changes one sets the other by the same `units`.
- `story:presence-and-control-acts` (R151): a view field `online` of a subscription, `now` against
  `last_beat_at` plus `online_for_seconds`, a stored time plus a stored integer; a reader computes
  it from the two stored fields.

Clears when an ESS release accepts a sum of two fields or of a row set in a guard, and `now`
against a stored timestamp plus a stored integer; routed to ESS by the owner's operator.

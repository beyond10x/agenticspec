---
format: aep.planning-md/3
id: story:claim-units-and-wait
kind: story
status: implemented
title: A claim holds several units, names its run and gives up after a wait limit
relations:
- decomposes: epic:building-blocks
- depends_on: story:pool-order-priority
- depends_on: story:block-remainders
scope:
- confidence: cited
  path: blocks/8-place/resource.yaml
- confidence: cited
  path: blocks/ess-inputs.yaml
- confidence: inferred
  path: blocks/ports.json
- confidence: cited
  path: blocks/scenarios/resource
- confidence: inferred
  path: docs/blocks/8-place/resource.md
- confidence: inferred
  path: ui/views
revision: 11
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T23:00:38Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-30T06:20:49Z", actor: "human:operator", revision: 10}
- {from: "active", to: "implemented", at: "2026-11-30T10:05:42Z", actor: "human:operator", revision: 11, decided_on: {"recorded":{"test_result":1}}}
---
## Problem

R143 (adopter's R8, G10): an adopter modelling an operations setup, read against main 658f9d7. A
claim must be able to hold several slots, name the run it is for, and give up after a wait limit.
Example: a build job holds 4 of 40 slots at priority 10 and gives up after 600 s of waiting.

- A claim is for one unit (`agentic.resource.Claim`, `blocks/8-place/resource.yaml:66`), and
  `Pool.held` counts claims (`resource.yaml:49-51`).
- A claim names no run (`resource.yaml:70-90`; view `Claims`, `:629-642`); `story:block-remainders`
  M26 takes it.
- A queued claim waits until it is granted or withdrawn (`resource.yaml:104-123`); `Expired` is a
  held claim ended at its time limit (`:99-101`, `:115-117`).

The regression part (pool setting `order: [fifo, priority]`, claim priority, `job_limit` optional
for a queue) is `story:pool-order-priority`, landed first (edge `depends_on`).

## Outcome

- `Claim.units: Integer` (invariant `units > 0`). `RequestClaim` takes `units: Optional<Integer>`;
  the `queued` outcome sets `units: {input: units, else: 1}`, ESS's `else:` fallback for an
  omitted optional input, so a request without it stores `units: 1` through the one creating
  outcome. A request with `units` below 1 is refused (`no-units`, error `NoUnits`; `when:` over
  `all: [defined(units), units < 1]`).
- `Pool.held` becomes the count of units held (invariant `held <= capacity` holds), and new
  `Pool.free: Integer`, the units not held (invariants `free >= 0`, `free <= capacity`).
  `CreatePool` sets `free` to `capacity`.
- `GrantClaim`, `ReleaseClaim`, `ExpireClaim` and `KillClaim` take `units: Integer`, the claim's
  units: a value other than the claim's is refused (`units-mismatch`, error `UnitsMismatch`; a
  related-row guard `units != input.units`, after the state check, `not-queued` or `not-held`,
  and in `ExpireClaim` after `limit-not-reached`). They set `held` and `free` with
  `{expr: "subject.held + input.units"}` and the like on the pool, the addressed row.
- `GrantClaim` refuses a claim of more units than are free (`too-few-free-units`, error
  `TooFewFreeUnits`; a related-row guard `free < input.units` on the pool); the claim stays
  queued. `PoolFull` keeps its meaning: every unit is held (`held >= capacity`), checked first.
- `Claim.run_id`, its `RequestClaim` input and its `Claims` view field are `story:block-remainders`
  M26's; this story reads them in `claim-of-four-for-a-run`.
- `Claim.wait_until: Optional<Timestamp>`, taken by `RequestClaim`: the claimant sets the deadline
  (request time plus its wait limit), as the scheduler sets `held_until` on a grant.
- New state `WaitExpired` (terminal) and transition `give_up` from `Queued` to `WaitExpired`;
  `Expired` keeps its meaning. New command `ExpireWait` (actor `Scheduler`; input claim_id),
  outcomes in this declared order:
  - `no-wait-limit`: `when_subject` over `not defined(wait_until)`, error `NoWaitLimit`;
  - `wait-not-over`: `when_subject` over `all: [defined(wait_until), wait_until > now]`, error
    `WaitNotOver`; the `defined` term keeps an absent deadline out of the comparison;
  - `wait-expired`: moves the claim by `give_up` and emits `ClaimWaitExpired` (claim_id,
    pool_id);
  - `wrong-state`: a claim not `Queued`, error `ClaimStateConflict` (the existing error).
  The pool is not touched, as for `WithdrawClaim`.
- View `Claims` gains `units` and `wait_until`; view `Pools` gains `free`.
- Every guard compares a field with an input, with `now` or with a constant. The existing
  scenarios under `blocks/scenarios/resource` pass `units: 1` to the commands that now take it.

To be measured first: a `{expr: ...}` value in the pool's `sets:` of `GrantClaim`, a command that
tests a row set (`out-of-order`). If ESS refuses it, the unit count moves to
`ess-blocker:guard-arithmetic` and this story is revised.

## Scope

- `blocks/8-place/resource.yaml`: the fields, state, transition, command, errors, event and views
  above; the UNMAPPED note at `:99-103` names `WaitExpired`.
- Authored scenarios under `blocks/scenarios/resource`, listed in `blocks/ess-inputs.yaml`.
- Generated files through `task docs:generate` (`docs/blocks/8-place/resource.md`,
  `blocks/ports.json`, `ui/views`).

## Shared surfaces

`blocks/8-place/resource.yaml` is also in the scope of the active `story:pool-order-priority`
(this story reads its `priority` and order guards) and `story:block-remainders`. This story owns
the whole multi-unit mechanism: `Claim.units`, the `units` input of `GrantClaim`, `ReleaseClaim`,
`ExpireClaim` and `KillClaim`, `UnitsMismatch`, `Pool.held` in units, `Pool.free` and
`TooFewFreeUnits`; M26 of `story:block-remainders` names this story as their owner and keeps a
claim's run and the queue order. This story reads M26's `Claim.run_id`, so it depends on
`story:block-remainders`, and on `story:pool-order-priority` (edges `depends_on`).

## Not in this story

- Blocked by an ESS limit (`ess-blocker:guard-arithmetic`):
  - checking that `wait_until` equals `queued_at` plus the wait limit the claimant asked for. The
    claimant sets it; the same holds for `held_until` today (`resource.yaml:77-80`);
  - the tie `held + free == capacity`, a sum of two stored values: no invariant or guard states
    it. Every command that changes one sets the other by the same `units`, and the scenarios below
    read both.
- The simulator modelling multi-unit claims or a wait limit.

## Acceptance

ESS checks a scenario's views once, after its whole timeline. A step item below is that step's
outcome, error or event; a view item holds at the end of its scenario. Each scenario ends in the
state its view items name.

1. Scenario `claim-default-unit` (steps: `CreatePool` capacity 4; `RequestClaim` without `units`;
   `GrantClaim` with `units: 1`; `RequestClaim` with `units: 0`), step 3: outcome `granted`.
2. Same scenario, step 4: refused `NoUnits`.
3. At the end of `claim-default-unit`: the first claim's `Claims` row has `units: 1`.
4. At the end of `claim-default-unit`: the `Pools` row has `held: 1`.
5. Scenario `claim-units-held` (steps: `CreatePool` capacity 4; `RequestClaim` A with `units: 3`;
   `GrantClaim` A with `units: 3`), step 3: outcome `granted`.
6. At the end of `claim-units-held`: the `Pools` row has `held: 3`.
7. At the end of `claim-units-held`: the `Pools` row has `free: 1`.
8. Scenario `claim-units-refused` (steps: `CreatePool` capacity 4; claim A of `units: 3` requested
   and granted; `RequestClaim` B with `units: 2`; `GrantClaim` B with `units: 1`; `GrantClaim` B
   with `units: 2`), step 5: refused `UnitsMismatch`.
9. Same scenario, step 6: refused `TooFewFreeUnits`.
10. At the end of `claim-units-refused`: B's `Claims` row has `state: Queued`.
11. Scenario `claim-units-after-release` (steps: `CreatePool` capacity 4; claim A of `units: 3`
    requested and granted; `RequestClaim` B with `units: 2`; `ReleaseClaim` A with `units: 2`;
    `ReleaseClaim` A with `units: 3`; `GrantClaim` B with `units: 2`), step 5: refused
    `UnitsMismatch`.
12. Same scenario, step 6: outcome `released`.
13. Same scenario, step 7: outcome `granted`.
14. At the end of `claim-units-after-release`: the `Pools` row has `held: 2`.
15. At the end of `claim-units-after-release`: the `Pools` row has `free: 2`.
16. Scenario `claim-units-expired` (steps, on 2026-12-01: `CreatePool` capacity 4 at 09:00:00Z;
    `RequestClaim` A with `units: 3` at 09:00:01Z; `GrantClaim` A with `units: 3`,
    `held_until: 2026-12-01T09:10:02Z` at 09:00:02Z; `RequestClaim` B with `units: 1` at
    09:00:03Z; `GrantClaim` B with `units: 1`, `held_until: 2026-12-01T09:20:04Z` at 09:00:04Z;
    `ExpireClaim` A with `units: 2` at 09:10:05Z; `ExpireClaim` A with `units: 3` at 09:10:06Z),
    step 6: refused `UnitsMismatch`. A's limit has passed, so `limit-not-reached`
    (`held_until > now`, `resource.yaml:509-513`) does not answer.
17. Same scenario, step 7: outcome `expired`.
18. At the end of `claim-units-expired`: the `Pools` row has `held: 1`.
19. At the end of `claim-units-expired`: the `Pools` row has `free: 3`.
20. Scenario `claim-units-killed` (steps: `CreatePool` capacity 4; claim A of `units: 3` requested
    and granted; claim B of `units: 1` requested and granted; `KillClaim` A with `units: 1`;
    `KillClaim` A with `units: 3`), step 6: refused `UnitsMismatch`.
21. Same scenario, step 7: outcome `killed`.
22. At the end of `claim-units-killed`: the `Pools` row has `held: 1`.
23. At the end of `claim-units-killed`: the `Pools` row has `free: 3`.
24. Scenario `claim-of-four-for-a-run` (steps: `CreatePool` capacity 40, order `Priority`;
    `RequestClaim` with `units: 4`, `priority: 10`,
    `run_id: 00000000-0000-4000-8000-0000000000c1`; `GrantClaim` with `units: 4`), step 3: outcome
    `granted`.
25. At the end of `claim-of-four-for-a-run`: the `Claims` row has
    `run_id: 00000000-0000-4000-8000-0000000000c1`.
26. At the end of `claim-of-four-for-a-run`: the `Pools` row has `free: 36`.
27. Scenario `wait-limit` (steps: `CreatePool` capacity 1; `RequestClaim` at 2026-12-01T09:00:00Z
    with `wait_until: 2026-12-01T09:10:00Z`, 600 s; `ExpireWait` at 2026-12-01T09:09:59Z, 599 s;
    `ExpireWait` at 2026-12-01T09:10:01Z, 601 s; `ExpireWait` at 2026-12-01T09:10:02Z), step 3:
    refused `WaitNotOver`.
28. Same scenario, step 4: outcome `wait-expired`.
29. Same scenario, step 4: event `ClaimWaitExpired` with the claim's `claim_id`.
30. Same scenario, step 5, on the claim now `WaitExpired`: refused `ClaimStateConflict`.
31. At the end of `wait-limit`: the `Claims` row has `state: WaitExpired`.
32. At the end of `wait-limit`: the `Claims` row has `wait_until: 2026-12-01T09:10:00Z`.
33. At the end of `wait-limit`: the `Queue` view of the pool has 0 rows.
34. Scenario `wait-no-limit` (steps: `CreatePool` capacity 1; `RequestClaim` without `wait_until`;
    `ExpireWait`), step 3: refused `NoWaitLimit`, declared before `wait-not-over`.
35. `task check:blocks` passes (it runs `ess specify validate --path blocks --strict-requires`).
36. The test step: no test over 60 s, the step within 120 s.


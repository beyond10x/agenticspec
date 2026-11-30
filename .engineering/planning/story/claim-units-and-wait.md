---
format: aep.planning-md/3
id: story:claim-units-and-wait
kind: story
status: proposed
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
revision: 6
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T23:00:38Z", actor: "human:operator", revision: 2}
---
## Problem

R143 (adopter's R8, G10): an adopter modelling an operations setup, read against main 658f9d7. A
claim must be able to hold several slots, name the run it is for, and give up after a wait limit.
Example: a build job holds 4 of 40 slots at priority 10 and gives up after 600 s of waiting.

- A claim is for one unit (`agentic.resource.Claim`, `blocks/8-place/resource.yaml:66`), and
  `Pool.held` counts claims (`resource.yaml:49-51`).
- A claim names no run (`resource.yaml:70-90`; view `Claims`, `:629-642`).
- A queued claim waits until it is granted or withdrawn (`resource.yaml:104-123`); `Expired` is a
  held claim ended at its time limit (`:99-101`, `:115-117`).

The regression part (pool setting `order: [fifo, priority]`, claim priority, `job_limit` optional
for a queue) is `story:pool-order-priority`, landed first (edge `depends_on`).

## Outcome

- `Claim.units: Integer` (invariant `units > 0`). `RequestClaim` takes `units: Optional<Integer>`;
  a request without it stores `units: 1`; a request with `units` below 1 is refused (`no-units`,
  error `NoUnits`).
- `Pool.held` becomes the count of units held (invariant `held <= capacity` holds), and new
  `Pool.free: Integer`, the units not held (invariants `free >= 0`, `free <= capacity`).
  `CreatePool` sets `free` to `capacity`.
- `GrantClaim`, `ReleaseClaim`, `ExpireClaim` and `KillClaim` take `units: Integer`, the claim's
  units: a value other than the claim's is refused (`units-mismatch`, error `UnitsMismatch`; a
  related-row guard `units != input.units`). They set `held` and `free` with
  `{expr: "subject.held + input.units"}` and the like on the pool, the addressed row.
- `GrantClaim` refuses a claim of more units than are free (`too-few-free-units`, error
  `TooFewFreeUnits`; a related-row guard `free < input.units` on the pool); the claim stays
  queued. `PoolFull` keeps its meaning: every unit is held (`held >= capacity`), checked first.
- `Claim.run_id: Optional<agentic.shared.RunId>`, taken by `RequestClaim`.
- `Claim.wait_until: Optional<Timestamp>`, taken by `RequestClaim`: the claimant sets the deadline
  (request time plus its wait limit), as the scheduler sets `held_until` on a grant.
- New state `WaitExpired` (terminal) and transition `give_up` from `Queued` to `WaitExpired`;
  `Expired` keeps its meaning. New command `ExpireWait` (actor `Scheduler`; input claim_id): a
  `when_subject` guard `wait_until > now` refuses (`wait-not-over`, error `WaitNotOver`); a claim
  without `wait_until` is refused (`no-wait-limit`, error `NoWaitLimit`); outcome `wait-expired`
  moves the claim by `give_up` and emits `ClaimWaitExpired` (claim_id, pool_id). The pool is not
  touched, as for `WithdrawClaim`.
- View `Claims` gains `units`, `run_id`, `wait_until`; view `Pools` gains `free`.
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
(this story reads its `priority` and order guards) and `story:block-remainders`, whose M26 lists
multi-unit claims and a claim's run. This story depends on both (edges `depends_on`). M26 owns
what its acceptance states and lands it first: `Claim.units`, a grant counted in units (a pool of
4, a claim of 3 leaves 1 unit, a second claim of 2 waits) and `Claim.run_id`. This story owns the
rest of R143: the default of 1, the refusal names, `Pool.free` if M26 did not take it, the view
fields and the wait limit. The Outcome above is the whole target; what M26 already landed of it is
checked here, not built again.

## Not in this story

- Blocked by an ESS limit (`ess-blocker:guard-arithmetic`): checking that `wait_until` equals
  `queued_at` plus the wait limit the claimant asked for. The claimant sets it; the same holds for
  `held_until` today (`resource.yaml:77-80`).
- The simulator modelling multi-unit claims or a wait limit.

## Acceptance

1. Scenario `claim-default-unit`, step 2: pool capacity 4; `RequestClaim` without `units`: the
   `Claims` row has `units: 1`.
2. Same scenario, step 3: `GrantClaim` with `units: 1`: outcome `granted`, and the `Pools` row has
   `held: 1`.
3. Same scenario, step 4: `RequestClaim` with `units: 0`: refused `NoUnits`.
4. Scenario `claim-units`, step 3: pool capacity 4; claim A of `units: 3`; `GrantClaim` A with
   `units: 3`: the `Pools` row has `held: 3`.
5. After step 3: the `Pools` row has `free: 1`.
6. Same scenario, step 5: claim B of `units: 2` queued; `GrantClaim` B with `units: 1`: refused
   `UnitsMismatch`.
7. Same scenario, step 6: `GrantClaim` B with `units: 2` while A holds 3: refused
   `TooFewFreeUnits`; no `ClaimGranted`.
8. Same scenario, step 7: `ReleaseClaim` A with `units: 3`: outcome `released`, and the `Pools`
   row has `held: 0`.
9. Same scenario, step 8: `GrantClaim` B with `units: 2`: outcome `granted`, and the `Pools` row
   has `held: 2`.
10. Scenario `claim-of-four-for-a-run`, step 2: pool capacity 40, order `Priority`; `RequestClaim`
    with `units: 4`, `priority: 10`, `run_id: 00000000-0000-4000-8000-0000000000c1`: the `Claims`
    row has `run_id: 00000000-0000-4000-8000-0000000000c1`.
11. Same scenario, step 3: `GrantClaim` with `units: 4`: outcome `granted`, and the `Pools` row has
    `free: 36`.
12. Scenario `wait-limit`, step 2: `RequestClaim` at 2026-12-01T09:00:00Z with
    `wait_until: 2026-12-01T09:10:00Z` (600 s): the `Claims` row has that `wait_until`.
13. Same scenario, step 3: `ExpireWait` at 2026-12-01T09:09:59Z (599 s): refused `WaitNotOver`.
14. Same scenario, step 4: `ExpireWait` at 2026-12-01T09:10:01Z (601 s): outcome `wait-expired`,
    event `ClaimWaitExpired`.
15. After step 4: the `Claims` row has `state: WaitExpired`.
16. After step 4: the `Queue` view of the pool has no row for the claim.
17. Same scenario, step 6: a second claim queued at step 5 without `wait_until`; `ExpireWait` on
    it: refused `NoWaitLimit`.
18. `task check:blocks` passes (it runs `ess specify validate --path blocks --strict-requires`).
19. The test step: no test over 60 s, the step within 120 s.

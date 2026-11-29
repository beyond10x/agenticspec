---
format: aep.planning-md/3
id: story:claim-units-and-wait
kind: story
status: proposed
title: A claim holds several units, names its run and gives up after a wait limit
relations:
- decomposes: epic:building-blocks
- depends_on: story:pool-order-priority
- informed_by: story:block-remainders
scope:
- confidence: cited
  path: blocks/8-place/resource.yaml
- confidence: cited
  path: blocks/scenarios/resource
revision: 3
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T23:00:38Z", actor: "human:operator", revision: 2}
---
## Problem

R143 (adopter's R8, G10): an adopter modelling an operations setup, read against main 658f9d7. A
claim must be able to hold several slots, name the run it is for, and give up after a wait limit.
Example: a build job holds 4 of 40 slots at priority high and gives up after 600 s of waiting. A
claim is one unit (`blocks/8-place/resource.yaml:27`).

The regression part (pool setting `order: [fifo, priority]` back, claim priority, `job_limit`
optional for a queue) is fixed by `story:pool-order-priority`. `story:block-remainders` M26 lists
multi-unit claims and a claim's run; they land here, and M26 counts them done with this story.

## Outcome

- `Claim.units` (default 1), `Claim.run_id: Optional`, `Claim.wait_limit_seconds: Optional`.
- `GrantClaim` refuses a claim whose units exceed the pool's free units.
- `ExpireWait` ends a queued claim past its wait limit.

## Acceptance

- Scenario `claim-units`: pool capacity 4, a claim of 3 held, a claim of 2 queued; `GrantClaim` on
  the second while 3 are held: refused (over capacity); after the release: granted.
- Scenario `wait-limit`: a claim queued with a wait limit of 600 s; `ExpireWait` before 600 s:
  refused; after: the claim ends expired and leaves the queue.
- A claim names its run, read back from the `Claims` view.
- `ess specify validate --path blocks --strict-requires` and `task check:blocks` pass.

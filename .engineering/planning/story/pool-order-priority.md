---
format: aep.planning-md/3
id: story:pool-order-priority
kind: story
status: implemented
title: Pool order fifo or priority is back; a queue pool needs no job_limit
relations:
- decomposes: epic:building-blocks
scope:
- confidence: cited
  path: CHANGELOG.md
- confidence: cited
  path: blocks/8-place/resource.yaml
- confidence: cited
  path: blocks/scenarios/resource
- confidence: cited
  path: blocks/settings.yaml
- confidence: cited
  path: crates/agenticspec-sim/src/settings.rs
- confidence: cited
  path: crates/agenticspec-sim/tests
revision: 5
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T23:00:35Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T23:00:35Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-30T06:10:55Z", actor: "human:operator", revision: 5, decided_on: {"recorded":{"test_result":1}}}
---
## Problem

R143 (adopter's R8, G10), regression part: an adopter modelling an operations setup, read against
main 658f9d7. Since `ac474742` a pool part's `job_limit` is required and `order` is refused as
`setting_unknown` (`blocks/settings.yaml:116-117`). A run queue of click requests in click order,
whose items have no hold limit, cannot be written, and no pool can grant by priority.

## Outcome

- Pool part setting `order: [fifo, priority]` is back as a declared setting (default `fifo`),
  read by the block's grant order.
- `agentic.resource.Claim.priority: Optional<Integer>`; under `order: priority`, `GrantClaim`
  grants by priority, then `queued_at`, and refuses a claim that is not first in that order.
- `job_limit` is optional for a pool of `kind: queue`, and stays required for the other kinds.
- The rest of the adopter's request (units, run, wait limit) is `story:claim-units-and-wait`.

## Acceptance

- `sim check` accepts `{block: pool, kind: queue, capacity: 4}` without `job_limit`, and accepts
  `order: priority`; it still refuses a build-slot pool without `job_limit`.
- Authored scenario `priority-first`: two queued claims on a pool ordered by priority, the later
  one with the higher priority: it is granted first, and granting the earlier first is refused.
- Under `order: fifo` the grant order is `queued_at`, as today.
- `ess specify validate --path blocks --strict-requires` and `task check:blocks` pass. Builds and
  tests through `slot`; no test over 60 s, the test step within 120 s, a pool job over 10 minutes
  is killed.

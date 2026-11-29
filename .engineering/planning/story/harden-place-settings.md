---
format: aep.planning-md/3
id: story:harden-place-settings
kind: story
status: implemented
title: The settings table follows the blocks; place, store, gateway and KPI gaps closed
relations:
- decomposes: epic:building-blocks
revision: 5
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T05:12:00Z", actor: "human:operator", revision: 2, decided_on: {"recorded":{"test_result":1}}}
- {from: "proposed", to: "active", at: "2026-11-29T05:12:00Z", actor: "human:operator", revision: 3, decided_on: {"recorded":{"test_result":1}}}
- {from: "active", to: "implemented", at: "2026-11-29T05:12:00Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

The settings table says what the blocks do, and the place, store, gateway and KPI blocks close their
small gaps. Hardening pass 2 (design review, guard analysis, mutation audit). Owner decisions in force: AddIngress accepts a Part or a reserved implied audience (owner, 2026-11-29); a settings text that contradicts its block follows the block; a rule the design states and the block lacks becomes a named refusal. Each fix has a scenario that failed first.

## Scope (findings to close)

- `blocks/settings.yaml` (settings follow the block, default taken):
  - workspace `kind` is a free string; make it the block's WorkspaceKind (Checkout, ScratchCopy,
    Worktree); four ladder architectures use `kind: snapshot`: say which kind they mean and fix
    them, or report why `snapshot` should become a variant;
  - question `default` and `default_after` contradict the block's required default_option and
    deadline;
  - pool `order` lifo and priority contradict the block's queued_at grant order (Claim has no
    priority): drop them from the settings and from the simulator's reading unless an architecture
    or experiment relies on them (then report and keep);
  - capacity and job_limit "without it, no limit" contradict the block (capacity > 0, a claim time
    limit).
  - `sim check` and the settings reader (`settings.rs`) follow; the settings docs page regenerates.
- `blocks/8-place/workspace.yaml`: SupersedeProposal refuses a Merged, Rejected or Superseded
  successor; RecordWrite scenarios for not-the-holder vs read-only and read-only vs past-expiry.
- `blocks/8-place/runtime.yaml`: StartInstance refuses a workload whose sandbox was retired.
- `blocks/3-capability/store.yaml`: authored scenarios for Writer/ReviseRecord and Reader/GetRecord
  grants (synthesis cannot arrange a Record); CreateStore seconds-missing vs record-type-missing.
- `blocks/2-intelligence/gateway.yaml`: a draining gateway refuses `gateway-not-serving` before
  `no-upstream` (its summary: "not admitted and not recorded").
- `blocks/10-evaluation/kpi.yaml`: the Block enum gains Store, Deployment and Trigger.

## Acceptance

Each finding has a scenario or test that failed first and passes; `task check` green; generated
pages regenerated.

## Not in scope

The other blocks (parallel stories).

## Delivered

In batch 10 (integration/2026-11-29-d, PR #53, merge 7e9c076). Open (ESS limits): StartInstance through two relations (design/ess-repro/guard-through-two-relations); gateway no-upstream order (design/ess-repro/missing-row-before-state).


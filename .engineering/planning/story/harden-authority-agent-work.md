---
format: aep.planning-md/3
id: story:harden-authority-agent-work
kind: story
status: implemented
title: Authority, agent, harness and work refuse what the design refuses
relations:
- decomposes: epic:building-blocks
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T05:11:58Z", actor: "human:operator", revision: 2, decided_on: {"recorded":{"test_result":1}}}
- {from: "proposed", to: "active", at: "2026-11-29T05:11:58Z", actor: "human:operator", revision: 3, decided_on: {"recorded":{"test_result":1}}}
- {from: "active", to: "implemented", at: "2026-11-29T05:11:59Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

The governance and agent blocks refuse what the design says is refused. Common part:
`hardening-common.md` beside this file.

## Scope (findings to close)

- `blocks/6-governance/authority.yaml`: DecideRequest Allow under a grant of another grantee
  (blocker; add `grant-does-not-cover` -> NoGrantCovers, take `allow-under-foreign-grant.yaml`); a
  scenario for a Deny by a Delegate without a delegation (mutation survivor); the Budget invariant
  `spent <= limit` declared; take the two `record-spend-*.yaml` scenarios.
- `blocks/4-agent/harness.yaml` + `blocks/4-agent/agent.yaml`: a tool call with no grant is refused
  (blocker): RequestToolCall refuses a tool the revision's tools list does not name, and a call with
  no authority decision is not allowed by any CallDecider; PublishRevision scenario for
  invalid-number with no model.
- `blocks/5-work/work.yaml`: OfferAssignment refuses a Retired agent revision; a scenario ending an
  assignment as Released; take `complete-offered-assignment.yaml`.
- `blocks/ports.json` via `crates/agenticspec-sim/src/contract/ports.rs` or the block: UseRevision is
  a report of `agent.revision` again, issued by an actor a runtime holds and accepted by its
  component (introduced since 263cf32); RequestToolCall is an intent of `tool.invoke`, not
  configuration.

## Acceptance

Each finding above has a scenario or test that failed first and passes; `task check` green; the
ports catalogue diff named in the report.

## Not in scope

Other blocks (parallel stories own them).

## Delivered

In batch 10 (integration/2026-11-29-d, PR #53, merge 7e9c076). Open: a tool outside the revision's tools list is not refused (ESS synthesis limit, design/ess-repro/synth-list-names-other-row).

---
format: aep.planning-md/3
id: story:delete-needs-approval
kind: story
status: implemented
title: A store record is deleted only after the authority approves it
relations:
- decomposes: epic:events-and-storage
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T15:38:37Z", actor: "human:operator", revision: 2, decided_on: {"recorded":{"test_result":1}}}
- {from: "proposed", to: "active", at: "2026-11-29T15:38:37Z", actor: "human:operator", revision: 3, decided_on: {"recorded":{"test_result":1}}}
- {from: "active", to: "implemented", at: "2026-11-29T15:38:37Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

A store record is deleted only after the authority approved it (owner decision D1 = A,
2026-11-29): the authority's approval drives the delete through a binding. Today
`blocks/3-capability/store.yaml` carries an UNMAPPED note that nothing refuses a delete no one
approved (`design/events-and-storage.md` names the rule).

## Scope

- `blocks/3-capability/store.yaml`: `DeleteRecord` is no longer issued freely by a store actor; the
  delete follows an approved authority decision (a binding from the authority's approval event to
  the store's delete command, the way other blocks bind across domains: read
  `blocks/bindings*.yaml` or the bindings section of `blocks/system.yaml` first). Name the request
  that asks for a delete (the authority's request with its action class) and what a rejected
  request leaves (the record stays).
- `blocks/6-governance/authority.yaml` only if the action class or request needs a new variant.
- Authored scenarios: approved request deletes the record; rejected request leaves it; a direct
  delete by the store's former actor is no longer granted.
- Remove the UNMAPPED note. `sim check` parity where the simulator deletes records.

## Acceptance

- Each scenario fails first, passes after; blocks synthesis keeps every store scenario it had or the
  report names what moved and why.
- Breaking change written in CHANGELOG (who may delete).
- `slot --timeout 30m task check` green.

## Not in scope

Retention-driven expiry of records.

## Delivered

In batch 13 (integration/2026-11-29-g, PR #58, merge bcff948673b805957f2ef502748cfe97a7a0e25f). Delete is an action class, always ApprovalRequired; binding delete-record-on-approval deletes on approval; ApproveDecision refuses an approval naming another record. Open: an approval that leaves record_id out is not refused; ESS 0.99.22 lets synthesis cover the binding.

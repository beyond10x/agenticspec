---
format: aep.planning-md/3
id: story:approver-rule
kind: story
status: implemented
title: 'An approver rule names who approves: a named person, a human other than the requester, not the author'
relations:
- decomposes: epic:building-blocks
- informed_by: story:governance-types
scope:
- confidence: cited
  path: blocks/6-governance/authority.yaml
- confidence: cited
  path: blocks/scenarios/authority
revision: 8
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T23:00:37Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-30T05:15:29Z", actor: "human:operator", revision: 7}
- {from: "active", to: "implemented", at: "2026-11-30T06:37:20Z", actor: "human:operator", revision: 8, decided_on: {"recorded":{"test_result":1}}}
---
## Problem

R139 (adopter's R4, G35, G33): an adopter modelling an operations setup, read against main
658f9d7. An approval must be able to require a named person, or any human other than the
requester, or anyone but the author; and a grant or delegation must be recorded by its issuer, not
in another's name. Example: a cloud-resource change needs the owner's own approval; an agent
holding an Approve delegation must not approve its own request; a session must not record a
delegation from the owner to itself. `approver-not-permitted` is role-based
(`blocks/6-governance/authority.yaml:871-876`), and the delegator is a request field
(`blocks/1-principals/delegation.yaml:15-19`).

`story:governance-types` gaps 1 and 2 make the approver a principal reference with exclusions and
make a grant name an issuer who holds the right to grant it. This story adds the named rule, the
recorded approver and the check that the issuer is the caller.

## Outcome

- Enum `ApproverRule [NamedPrincipal, HumanNotRequester, NotAuthor]`; `Grant.approver_rule`,
  `Grant.named_approver: Optional<PrincipalId>`; `Grant.attribution` (the existing `Attribution`
  enum).
- `ApproveDecision` takes `approver_principal: PrincipalId`, the person or delegate who approves;
  `Decision.approved_by_principal` records it.
- `ApproveDecision` refuses with `ApproverNotPermitted`:
  - under `HumanNotRequester`, an `approver_principal` equal to the request's `requester_id`;
  - under `NamedPrincipal`, an `approver_principal` other than `named_approver`;
  - under `NotAuthor`, an `approver_principal` equal to the request's `author_id` (a new optional
    field of the request, the author of the subject).
- These guards compare an input with stored rows, not a caller attribute, so no ESS limit applies.

This story owns `story:governance-types` gap 1 (the approver as a principal with exclusions); that
gap's acceptance moves here. Gap 2 (a grant names an issuer who holds the right to grant it) stays
with `story:governance-types`.

Not in this story: refusing a grantor, revoker or delegator other than the caller
(`GrantAuthority`, `RevokeGrant`, `GrantDelegation`). It needs a caller attribute in a guard, which
ESS refuses (ESS-COMMAND-003; the note at `delegation.yaml:15-19`); routed to ESS by the owner's
operator.

## Acceptance

1. Scenario `requester-cannot-approve`, step 1: grant G with `HumanNotRequester`; a request by
   human H1 under G; `ApproveDecision` with approver `Human` and `approver_principal: H1`: refused
   `ApproverNotPermitted`.
2. Same scenario, step 2: `ApproveDecision` with approver `Human` and `approver_principal: H2`:
   `approved`, and the decision's `approved_by_principal` is H2.
3. Scenario `named-approver`, step 1: grant G with `NamedPrincipal` and `named_approver: P`;
   `ApproveDecision` with `approver_principal: Q` (Q ≠ P): refused `ApproverNotPermitted`.
4. Same scenario, step 2: `ApproveDecision` with `approver_principal: P`: `approved`,
   `approved_by_principal` is P.
5. Scenario `author-cannot-approve`: grant G with `NotAuthor`; a request whose `author_id` is H3;
   `ApproveDecision` with `approver_principal: H3`: refused `ApproverNotPermitted`.
6. `task check:blocks` passes (it runs `ess specify validate --path blocks --strict-requires`).

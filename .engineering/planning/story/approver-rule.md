---
format: aep.planning-md/3
id: story:approver-rule
kind: story
status: proposed
title: An approver rule names who approves, and the issuer of a grant is the caller
relations:
- decomposes: epic:building-blocks
- depends_on: story:governance-types
scope:
- confidence: cited
  path: blocks/1-principals/delegation.yaml
- confidence: cited
  path: blocks/6-governance/authority.yaml
- confidence: cited
  path: blocks/scenarios/authority
- confidence: cited
  path: blocks/scenarios/delegation
revision: 3
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T23:00:37Z", actor: "human:operator", revision: 2}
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

- Enum `ApproverRule [NamedPrincipal, HumanNotRequester, NotAuthor]`; `Grant.approver_rule` and
  `Grant.named_approver: Optional<PrincipalId>`; `Grant.attribution` (the existing `Attribution`
  enum).
- `Decision.approved_by_principal`.
- `ApproveDecision` refuses an approver who is the requester under `HumanNotRequester`, or not the
  named principal under `NamedPrincipal` (`ApproverNotPermitted`).
- `GrantAuthority`, `RevokeGrant` and `GrantDelegation` refuse a grantor, revoker or delegator
  other than the caller.

Blocked in part by an ESS limit: a caller attribute in a related-row guard (the issuer check, G33;
the block's note at `delegation.yaml:15-19` names ESS-COMMAND-003); routed to ESS by the owner's
operator.

## Acceptance

- Scenario `requester-cannot-approve`: grant G with `HumanNotRequester`; a request by agent A
  approved by A as Delegate: refused `ApproverNotPermitted`; approved by human H other than A:
  `approved`, `approved_by_principal = H`.
- Scenario `named-approver`: rule `NamedPrincipal` P; approval by human Q other than P: refused.
- `ess specify validate --path blocks --strict-requires` and `task check:blocks` pass.

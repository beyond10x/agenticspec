---
format: aep.planning-md/3
id: ess-blocker:caller-in-related-guard
kind: ess-blocker
status: open
title: ESS reads no caller attribute in a related-row guard and compares no two identifier types
relations:
- blocks: story:message-origin-checks
- blocks: story:posting-rules
revision: 2
---
## What is blocked

ESS refuses a caller attribute inside a related-row guard (ESS-COMMAND-003) and compares no two
identifier types (a `PartyId` with a `PrincipalId`, a `HarnessSessionId` with a `PartyId`). The
blocks note it at `channel.yaml:153-155`, `channel.yaml:914`, `delegation.yaml:15-19` and
`harness.yaml:1283-1291`.

Stories it stops, in whole or in part:

- `story:message-origin-checks` (R140), in part: that the caller's credential `principal` is the party's own principal or its session's, and that an Operator channel's delegate is its other party. `NotTheDelegate` and `TurnNotTheReaders` are stated through the input `from` and the credential, without this guard.
- `story:posting-rules` (R141): `RoleNotAllowed` and `NotInThatName`.
- Left out of `story:delegated-session-control` (R136) and `story:approver-rule` (R139): refusing a
  caller who is not the session's principal, its delegate, or a grant's issuer.

Clears when an ESS release accepts a caller attribute in `when_related` and a typed comparison
of two identifiers; routed to ESS by the owner's operator. The design critics of 2026-11-30 also
found layer-7 cycles in both stories (a channel-side read of a question's pick or answer) and
overlaps with `story:governance-types` gaps 5 and 7; both stories are revised when this clears.

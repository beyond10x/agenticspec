---
format: aep.planning-md/3
id: ess-blocker:caller-in-related-guard
kind: ess-blocker
status: open
title: ESS reads no caller attribute in a related-row guard and compares no two identifier types
relations:
- blocks: story:message-origin-checks
- blocks: story:posting-rules
- blocks: story:caller-checks-for-session-control-and-grants
revision: 3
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

## Released

ESS 0.99.25 states the first half, in format `ess/39`: a `when_related` predicate, each element of
its `all:`, and a row set's `where:` compare `caller.<attribute>` with `==` or `!=` against a field
of the same declared type (ess `website/docs/reference/predicates.md:29-30`,
`website/docs/reference/spec-versions.md:82`, `docs/design/caller-values.md:74-98`). On a copy of
the blocks at `ess/39`, 0.99.25 validates `delegate != caller.principal`, `delegator !=
caller.principal` and `principal_id != caller.principal` in a related-row guard, and refuses each
below `ess/39` as `unsupported_format_version`.

No release states the second half: 0.99.25 refuses `delegate != caller.party` as `type_mismatch`
("a caller attribute is compared with a field of its own type"; `caller-values.md:56-64`). The
parts that need it stay UNMAPPED.

0.99.26 is the first release whose synthesis writes the scenarios R140's guard shape cost
(`delegate != input.sender_principal`); `story:ess-pin-and-synthesis-time` moves the pin to it.
`story:caller-checks-in-related-guards` builds what `ess/39` allows for R140 and R141 and depends
on that story. This blocker clears when that story is implemented.

The block notes now stand at `blocks/7-collaboration/channel.yaml:130-133`, `:188-191`,
`:692-696`, `:1242-1244`, `blocks/1-principals/delegation.yaml:16-20` and
`blocks/4-agent/harness.yaml:1440-1445`.

---
format: aep.planning-md/3
id: story:posting-rules
kind: story
status: proposed
title: 'Posting rules per channel: a pick of the exact text, audience, in whose name, which role'
relations:
- decomposes: epic:building-blocks
- informed_by: story:governance-types
scope:
- confidence: cited
  path: blocks/7-collaboration/channel.yaml
- confidence: cited
  path: blocks/7-collaboration/question.yaml
- confidence: cited
  path: blocks/scenarios/channel
- confidence: cited
  path: blocks/settings.yaml
- confidence: cited
  path: crates/agenticspec-sim/src/settings.rs
- confidence: cited
  path: crates/agenticspec-sim/tests
revision: 3
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T23:00:37Z", actor: "human:operator", revision: 2}
---
## Problem

R141 (adopter's R6, G13, G18, G12): an adopter modelling an operations setup, read against main
658f9d7. An outbound post to an external audience must need the owner's pick of that exact text on
that channel; some channels take posts only in the owner's name; some channels are posted to by
one role alone. Example: a reply to an external party needs a pick whose digest equals the post's
content digest and whose channel is the post's channel; a user-only channel refuses a bot post;
only the coordinator role posts in a team channel.

- `PostMessage` reads no pick, question or audience (`blocks/7-collaboration/channel.yaml:1287-1345`).
- The channel part has only `kind` and `distribution` (`blocks/settings.yaml:82-86`).

A post refused when its pick bound another digest is `story:governance-types` gap 5; this story
adds the rule per channel that says when a pick is needed and who may post.

## Outcome

- Entity `PostingRule` (channel, `only_for: Optional<PrincipalId>`, `only_role: Optional<Name>`,
  `requires_pick: Boolean`, `refuse_unknown_audience: Boolean`).
- A question's `binds` gains `channel_id`.
- `PostMessage` refuses under the channel's rule: `PickMissing`, `PickForOtherText`,
  `PickForOtherChannel`, `AudienceUnknown`, `NotInThatName`, `RoleNotAllowed`.
- Channel part settings `audience` (the block's `Audience`) and a link field `as` (the principal
  part a link posts for), checked by `sim check`.

## Acceptance

- Scenario `external-post-needs-pick`: channel C External with `requires_pick`; a post with no
  pick: refused `PickMissing`; a pick of another digest: refused `PickForOtherText`; a pick of the
  same digest on C: `posted`.
- Scenario `unknown-audience`: audience absent and `refuse_unknown_audience`: refused
  `AudienceUnknown`.
- `ess specify validate --path blocks --strict-requires` and `task check:blocks` pass; tests through
  `slot`, no test over 60 s, the test step within 120 s.

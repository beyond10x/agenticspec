---
format: aep.planning-md/3
id: story:posting-rules
kind: story
status: proposed
title: 'Posting rules per channel: a pick of the exact text, audience and in whose name'
relations:
- decomposes: epic:building-blocks
- informed_by: story:governance-types
- depends_on: story:message-origin-checks
scope:
- confidence: cited
  path: blocks/0-foundation/shared.yaml
- confidence: cited
  path: blocks/7-collaboration/channel.yaml
- confidence: inferred
  path: blocks/9-composition/architecture.yaml
- confidence: cited
  path: blocks/ess-inputs.yaml
- confidence: inferred
  path: blocks/ports.json
- confidence: cited
  path: blocks/scenarios/channel
- confidence: cited
  path: blocks/settings.yaml
- confidence: inferred
  path: crates/agenticspec-sim/src/check.rs
- confidence: inferred
  path: crates/agenticspec-sim/src/nest.rs
- confidence: inferred
  path: crates/agenticspec-sim/tests/cases/check.rs
- confidence: inferred
  path: crates/agenticspec-sim/tests/cases/check_block_parity.rs
- confidence: inferred
  path: docs/blocks/7-collaboration/channel.md
- confidence: inferred
  path: docs/blocks/9-composition/architecture.md
- confidence: inferred
  path: ui/views
revision: 8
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

Read again on batch r (R148-R152, R154-R158 merged):

- `PostMessage` reads no pick and no rule (`blocks/7-collaboration/channel.yaml:1355-1460`).
- Landed and kept: the channel's audience, `Audience [Internal, External, Private, Unknown]`
  (`:80-86`), stored on `Channel.audience` (`:163-165`) from `OpenChannel` and
  `OpenSharedChannel` (`:790-791`, `:871-872`); an answer option binds a text by digest
  (`blocks/7-collaboration/question.yaml:40-45`).
- The channel part of an architecture has only `kind`, `distribution` and `delivery_delay`
  (`blocks/settings.yaml:95-99`).

The design critics found a layer-7 cycle in reading a question's pick from `PostMessage`
(`agentic.question` reads `agentic.channel`, `question.yaml:99-101`). This revision holds the pick
on the channel side, as R151 holds a control act there: the pick is a channel record, and the
question names nothing new. `ess-blocker:caller-in-related-guard` is worked around as in
`story:message-origin-checks` (R140): the caller's principal is a credential attribute, matched to
an input, and the input to a stored field.

A post refused when its pick bound another digest is `story:governance-types` gap 5; this story
takes that gap's `PostMessage` half.

## Outcome

The rule, on the channel:

- New struct `agentic.channel.PostingRule` (`only_for: Optional<PrincipalId>`, `requires_pick:
  Boolean`, `picker: Optional<PrincipalId>`, `refuse_unknown_audience: Boolean`);
  `Channel.posting_rule: Optional<PostingRule>`, in the `Channels` view.
- New actor `ChannelPolicy` (no attributes), may `SetPostingRule`: what sets the rules, as
  `agentic.question.Policy` sets decision kinds; the channel's opener does not.
- New command `SetPostingRule` (inputs `channel_id`, `rule`), outcomes in this order:
  `pick-without-picker` (input-only, `all: [rule.requires_pick == true, not
  defined(rule.picker)]`, new error `PickWithoutPicker`); `unknown`; `direct-channel`
  (`when_subject` `distribution == Direct`, `NotASharedChannel`); `closed`
  (`when_subject_state: [Closed]`, `ChannelStateConflict`); `set` (updates `Channel`, sets
  `posting_rule`, emits new event `PostingRuleSet`).

A pick of the exact text, on the channel:

- New identity `agentic.shared.PostPickId`; new entity `agentic.channel.PostPick` (`channel_id`,
  `content: Content`, `picked_by: PrincipalId`, `picked_at`), relations `references` `Channel` and
  `agentic.principal.Principal`, lifecycle `Recorded`; new view `PostPicks`.
- New command `RecordPick` (actor `Participant`; inputs `channel_id`, `content`, `picker:
  PrincipalId`), outcomes: `picker-not-the-caller` (`picker != caller.principal`, new error
  `NotThePicker`); `unknown-channel`; `not-the-picker` (predicate `all: [defined(posting_rule),
  defined(posting_rule.picker), posting_rule.picker != input.picker]`, `NotThePicker`); `picked`
  (emits new event `PostPicked`).
- `Post.pick_id: Optional<PostPickId>` (relation `pick`), in `Posted` and `Posts`.

`PostMessage` under the rule: new inputs `pick_id: Optional<PostPickId>` and `in_name_of:
Optional<PrincipalId>` (after R140's `sender_principal`); outcomes, in this declared order:

- `own-name-not-the-callers` after R140's `delegate-unnamed`: input-only `all:
  [defined(in_name_of), not defined(delegation_id), in_name_of != caller.principal]`, new error
  `NotInThatName`;
- `unknown-pick` after R140's `unknown-delegation`: `exists: false` via `input.pick_id`, new error
  `UnknownPick`;
- after R140's `delegation-not-active`, before `not-subscribed`:
  - `delegated-for-another`: `when: defined(in_name_of)`, via `input.delegation_id`, predicate
    `delegator != input.in_name_of`, `NotInThatName`;
  - `not-in-that-name`: via `input.channel_id`, `all: [defined(posting_rule),
    defined(posting_rule.only_for), any: [not defined(input.in_name_of), posting_rule.only_for !=
    input.in_name_of]]`, `NotInThatName`;
  - `audience-unknown`: via `input.channel_id`, `all: [defined(posting_rule),
    posting_rule.refuse_unknown_audience == true, any: [not defined(audience), audience ==
    Unknown]]`, new error `AudienceUnknown`;
  - `pick-missing`: `when: not defined(pick_id)` beside the predicate `all: [defined(posting_rule),
    posting_rule.requires_pick == true]`, new error `PickMissing`;
  - `pick-for-other-text`: via `input.pick_id`, `content.digest != input.content.digest`, new
    error `PickForOtherText`;
  - `pick-for-other-channel`: via `input.pick_id`, `channel_id != input.channel_id`, new error
    `PickForOtherChannel`;
- `posted` sets `pick_id`.

The architecture document:

- `blocks/settings.yaml`, channel part: `audience` (`type: enum, enum: agentic.channel.Audience`),
  which `sim check` already types through the table.
- A link key `as`: the principal part a link posts for. `sim check` refuses an `as` naming no part
  (`unknown_link_parts`) and one naming a part that is no principal (new rule
  `as_not_principal`); the architecture block's `Link` gains `as_part_id` and `AddLink` refuses the
  same (`AsNotPrincipal`), so the parity cases hold.

`ess specify validate --strict-requires` (0.99.22) accepted every ESS form above, with R140's
forms, on a copy of the blocks (no warning beyond the tree's), and `scripts/check-layers.sh`
passed on it: `agentic.channel` reads nothing of `agentic.question`.

## Scope

- `blocks/7-collaboration/channel.yaml`: the struct, field, entity, actor, two commands, the
  `PostMessage` inputs and outcomes, errors, events, views, `Participant`'s `may`, the summary.
- `blocks/0-foundation/shared.yaml`: `PostPickId`.
- Authored scenarios under `blocks/scenarios/channel/` (three new), listed in
  `blocks/ess-inputs.yaml`.
- `blocks/settings.yaml`: `audience`.
- `blocks/9-composition/architecture.yaml`: `Link.as_part_id`, the `AddLink` input and refusal.
- `crates/agenticspec-sim/src/check.rs` (and `nest.rs`, which renames a nested part's link ends):
  the `as` key and `as_not_principal`; tests in `crates/agenticspec-sim/tests/cases/`
  (`check.rs`, `check_block_parity.rs`).
- Generated through `task docs:generate` and `task ui:panels`: `docs/blocks/`, `blocks/ports.json`,
  `ui/views`.

## Shared surfaces

- `blocks/7-collaboration/channel.yaml`, `PostMessage`: also edited by `story:message-origin-checks`
  (R140), which this story depends on (`Participant.principal`, `sender_principal`, the delegation
  outcomes). Insertion points are named under Outcome; everything else of this story is new rows.
- `blocks/ess-inputs.yaml`: this story inserts its scenarios after
  `scenarios/channel/queue-post-taken-once.yaml`; R140 appends at the end of the list.
- `blocks/0-foundation/shared.yaml`: R140 adds `ProofCheckId`, this story `PostPickId`; each one
  line after `ControlActId`, whichever lands second rebases.
- `story:governance-types` gap 5 keeps `TakePost` and `MergeProposal`.

## Not in this story

- `RoleNotAllowed` (`ess-blocker:caller-in-related-guard`): a role is a field of an agent's
  revision and its session (`AgentRevision.role`, `HarnessSession.role`), not of every party's
  credential; refusing a post by it reads the caller's session row in a related-row guard. The
  block marks it UNMAPPED at `PostingRule`.
- That the credential's `principal` is the party's own (`ess-blocker:caller-in-related-guard`, as
  in R140).
- A pick joined to the question it answered, or a question option naming a channel: the channel
  reads nothing of `agentic.question` (rule 5); the runtime records the pick from the answer, as
  it records a control act. Not an ESS limit.
- A pick used once: a pick allows its text on its channel until nothing refers to it.

## Acceptance

ESS checks a scenario's views once, after its whole timeline. A step item below is that step's
outcome, error or event; a view item holds at the end of its scenario. Each `Participant` caller
names `party`, `party_kind: Principal` and `principal`, the same id. Content `X1` is
`{digest: sha256-reply-1, length: 300, class: message}`, `X2` the same with `sha256-reply-2`.

1. Scenario `external-post-needs-pick` (`blocks/scenarios/channel/external-post-needs-pick.yaml`,
   on 2026-12-03 from 09:00:00Z): 1 `OpenSharedChannel` by A `00000000-0000-4000-8000-0000000141a1`,
   kind `Chat`, distribution `Topic`, ordered true, may_lose false, audience `External` (C,
   captured); 2 the same (C2); 3 `SetPostingRule`, actor `ChannelPolicy`, C, rule
   `{requires_pick: true, picker: O, refuse_unknown_audience: false}`, O `...141b1`: outcome
   `set`, event `PostingRuleSet`.
2. Same scenario, 4 `SetPostingRule` C, rule `{requires_pick: true, refuse_unknown_audience:
   false}`: refused `PickWithoutPicker`.
3. Same scenario, 5 `Subscribe` C, party A; 6 `RecordPick` by O, channel C, content X1, picker O
   (K1, captured from `PostPicked`): outcome `picked`.
4. Same scenario, 7 `RecordPick` by O, C, X2 (K2); 8 `RecordPick` by O, C2, X1 (K3); 9
   `RecordPick` by A, C, X1, picker A: refused `NotThePicker`.
5. Same scenario, 10 `RecordPick` by A, C, X1, picker O: refused `NotThePicker`.
6. Same scenario, 11 `PostMessage` on C by A, from A, act `Inform`, content X1, no pick: refused
   `PickMissing`.
7. Same scenario, 12 the same with pick K2: refused `PickForOtherText`.
8. Same scenario, 13 the same with pick K3: refused `PickForOtherChannel`.
9. Same scenario, 14 the same with pick `...141k9`, never recorded: refused `UnknownPick`.
10. Same scenario, 15 the same with pick K1: outcome `posted`, event `Posted` with `pick_id` K1.
11. At the end of `external-post-needs-pick`: the `Posts` view contains a row with `pick_id` K1;
    the `PostPicks` view contains a row K1 with `picked_by` O; the `Channels` row of C has
    `posting_rule.requires_pick: true`.
12. Scenario `unknown-audience` (`blocks/scenarios/channel/unknown-audience.yaml`, on 2026-12-03
    from 10:00:00Z): 1-3 `OpenSharedChannel` by A, `Chat`, `Topic`: no audience (C1), audience
    `Unknown` (C2), audience `Internal` (C3); 4-6 `SetPostingRule` on each, rule `{requires_pick:
    false, refuse_unknown_audience: true}`; 7-9 `Subscribe` A to each; 10 `PostMessage` on C1 by A,
    content X1: refused `AudienceUnknown`.
13. Same scenario, 11 the same on C2: refused `AudienceUnknown`.
14. Same scenario, 12 the same on C3: outcome `posted`.
15. Scenario `post-in-owners-name` (`blocks/scenarios/channel/post-in-owners-name.yaml`, on
    2026-12-03 from 11:00:00Z): 1 `RegisterPrincipal` O `...141b1` (Human); 2 `RegisterPrincipal`
    B `...141c1` (Agent); 3 `GrantDelegation` d1 `...141d1` from O to B, action `Publish`; 4
    `OpenSharedChannel` by O, `Chat`, `Topic` (C); 5 `SetPostingRule` C, rule `{only_for: O,
    requires_pick: false, refuse_unknown_audience: false}`; 6 `Subscribe` C, party O, by O; 7
    `Subscribe` C, party B, by B; 8 `PostMessage` on C by B, from B, content X1, no in_name_of:
    refused `NotInThatName`.
16. Same scenario, 9 the same with in_name_of O and no delegation: refused `NotInThatName`.
17. Same scenario, 10 the same with delegation d1, sender_principal B, in_name_of B: refused
    `NotInThatName`.
18. Same scenario, 11 the same with delegation d1, sender_principal B, in_name_of O: outcome
    `posted`, event `Posted` with `delegation_id` d1.
19. Same scenario, 12 `PostMessage` on C by O, from O, in_name_of O: outcome `posted`.
20. `agenticspec sim check` on an architecture whose channel part sets `audience: external`
    reports no refusal; with `audience: everyone` it refuses `setting_invalid` (a case in
    `crates/agenticspec-sim/tests/cases/check.rs`).
21. `sim check` refuses a link with `as` naming no part (`unknown_link_parts`) and one with `as`
    naming an agent part (`as_not_principal`), and accepts `as` naming a principal part (cases in
    `check.rs`); `check_block_parity.rs` names `AddLink`, its outcome and `AsNotPrincipal`.
22. `task check:blocks`, `task check:ports` and `task check:generated` pass (it runs `ess specify
    validate --path blocks --strict-requires` and `task check:layers`), with the existing channel
    scenarios unchanged beyond R140's `principal:`.
23. The test step: no test over 60 s, the step within 120 s.

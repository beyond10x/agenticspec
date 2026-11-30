---
format: aep.planning-md/3
id: story:posting-rules
kind: story
status: implemented
title: 'Posting rules per channel: a pick of the exact text, audience and in whose name'
relations:
- decomposes: epic:building-blocks
- informed_by: story:governance-types
- depends_on: story:message-origin-checks
scope:
- confidence: cited
  path: CHANGELOG.md
- confidence: inferred
  path: architectures/projections
- confidence: cited
  path: blocks/0-foundation/shared.yaml
- confidence: cited
  path: blocks/7-collaboration/channel.yaml
- confidence: inferred
  path: blocks/9-composition/architecture.yaml
- confidence: cited
  path: blocks/components.yaml
- confidence: cited
  path: blocks/ess-inputs.yaml
- confidence: inferred
  path: blocks/ports.json
- confidence: cited
  path: blocks/scenarios/architecture/link-as-not-principal.yaml
- confidence: cited
  path: blocks/scenarios/channel
- confidence: cited
  path: blocks/settings.yaml
- confidence: inferred
  path: bundles
- confidence: cited
  path: crates/agenticspec-docs/src/arch.rs
- confidence: cited
  path: crates/agenticspec-patch/src/lib.rs
- confidence: inferred
  path: crates/agenticspec-patch/tests
- confidence: inferred
  path: crates/agenticspec-sim/src/check.rs
- confidence: inferred
  path: crates/agenticspec-sim/src/nest.rs
- confidence: inferred
  path: crates/agenticspec-sim/tests/cases/check.rs
- confidence: inferred
  path: crates/agenticspec-sim/tests/cases/check_block_parity.rs
- confidence: cited
  path: crates/agenticspec-sim/tests/cases/replay_base.sha256
- confidence: inferred
  path: crates/agenticstudio/src/generated/architecture
- confidence: cited
  path: design/building-blocks.md
- confidence: inferred
  path: docs/architectures
- confidence: inferred
  path: docs/blocks/0-foundation/shared.md
- confidence: inferred
  path: docs/blocks/1-principals/principal.md
- confidence: inferred
  path: docs/blocks/7-collaboration/channel.md
- confidence: inferred
  path: docs/blocks/9-composition/architecture.md
- confidence: inferred
  path: docs/blocks/index.md
- confidence: inferred
  path: docs/catalog
- confidence: inferred
  path: docs/fields
- confidence: inferred
  path: docs/kpis-catalogue.md
- confidence: cited
  path: kpis/catalogue.yaml
- confidence: inferred
  path: ui/operator/built
- confidence: inferred
  path: ui/views
- confidence: inferred
  path: website/src/generated
- confidence: inferred
  path: website/static/architectures
- confidence: inferred
  path: website/static/catalog
- confidence: inferred
  path: website/static/fields
revision: 17
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T23:00:37Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-30T15:11:56Z", actor: "human:operator", revision: 16}
- {from: "active", to: "implemented", at: "2026-11-30T17:20:45Z", actor: "human:operator", revision: 17, decided_on: {"recorded":{"test_result":1}}}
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

The open `blocks` edge from `ess-blocker:caller-in-related-guard` to this story is kept: it stops
only the parts listed under "Not in this story", which stay UNMAPPED until it clears. Everything
under Outcome is stated without the blocked guard and does not wait on it.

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
- `SetPostingRule` only updates a `Channel`, so `blocks/ports.json` gives it the role
  `administration` (`crates/agenticspec-sim/src/contract/ports.rs:978-990`), and the network
  component accepts it: `accepts.commands` of `blocks/components.yaml` gains
  `agentic.channel.SetPostingRule` (`AGENTS.md:127-131`; the test
  `the_network_component_accepts_every_entry_command_an_export_may_serve`,
  `crates/agenticspec-sim/tests/cases/control_plane.rs:228-253`, holds the list). `RecordPick`
  creates a row (role `configuration`) and is not accepted.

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

`PostMessage` under the rule: new inputs `pick_id: Optional<PostPickId>`, `in_name_of:
Optional<PrincipalId>` and `picked_by: Optional<PrincipalId>` (after R140's `sender_principal`);
outcomes, in this declared order:

- `own-name-not-the-callers` after R140's `delegate-unnamed`: input-only `all:
  [defined(in_name_of), not defined(delegation_id), in_name_of != caller.principal]`, new error
  `NotInThatName`;
- `unknown-pick` after R140's `unknown-delegation`: `exists: false` via `input.pick_id`, new error
  `UnknownPick`;
- after `entry-too-long` (which follows `entry-missing`, both after R140's
  `delegation-not-active`) and before `not-subscribed`, so the declared order runs
  `channel-closed`, R140's `not-the-delegate` and `delegation-not-active`, `entry-missing`,
  `entry-too-long`, the eight outcomes below, `not-subscribed`. A board post with no entry and no
  pick on a channel whose rule requires a pick is refused `EntryKindMissing`, not `PickMissing`:
  the board's input refusals answer before the rule's. ESS's precedence leaves this order to the
  declaration: under the one rule (`ess/27`; the blocks are `ess/37`) `entry-missing`,
  `entry-too-long`, these eight and `not-subscribed` all read a related row (`entry-missing` and
  `pick-missing` an input test beside the row's predicate), so all answer at step 4 (the rows
  around the addressed record), in declaration order. Only `unknown-pick`, an `exists: false`,
  leads that step whatever its place, and the input-only `delegate-unnamed` and
  `own-name-not-the-callers` answer at step 1, before every row:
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
  - `pick-by-another`: via `input.pick_id`, `any: [not defined(input.picked_by), picked_by !=
    input.picked_by]`, `NotThePicker`;
  - `picker-replaced`: `when: defined(pick_id)` beside via `input.channel_id`, `all:
    [defined(posting_rule), posting_rule.requires_pick == true, any: [not
    defined(posting_rule.picker), not defined(input.picked_by), posting_rule.picker !=
    input.picked_by]]`, `NotThePicker`;
- `posted` sets `pick_id`.

A pick holds against the rule in force when the post is made, not only when the pick was
recorded. `RecordPick` checks the picker against the rule then in force, so a pick recorded
before `SetPostingRule`, or by a picker the rule has since replaced, would still satisfy
`requires_pick`. The pick stores its picker (`picked_by`); `PostMessage` holds the input
`picked_by` to the pick's row (`pick-by-another`) and to the channel's current rule
(`picker-replaced`), one related row each, as R140 matches `sender_principal` to the delegation.
`ess specify validate --strict-requires` (0.99.22) accepted the two outcomes on a copy of the
blocks with the forms they read (`PostingRule`, `Channel.posting_rule`, `PostPick`, the
`PostMessage` inputs and `unknown-pick`, `pick-missing` beside them): no warning beyond the
tree's 16; the only refusals were the channel scenarios' callers without R140's `principal:`.
On that copy ESS-COMMAND-004 refused `unknown-pick` declared after the channel's row guards and
asks for it before `direct-channel`, which is where it stands above (after `unknown-delegation`,
which follows `unknown-channel`).

The architecture document:

- `blocks/settings.yaml`, channel part: `audience` (`type: enum, enum: agentic.channel.Audience`),
  which `sim check` already types through the table.
- A link key `as`: the principal part a link posts for. `sim check` refuses an `as` naming no part
  (`unknown_link_parts`) and one naming a part that is no principal (new rule
  `as_not_principal`); the architecture block's `Link` gains `as_part_id` and `AddLink` refuses the
  same (`AsNotPrincipal`), so the parity cases hold.
- `AddLink` takes `as_part_id: Optional<agentic.shared.PartId>` (relation `as` of `Link` to
  `Part`), with three outcomes placed as those of `over_part_id`
  (`blocks/9-composition/architecture.yaml:1076-1094`): `no-such-as-part` (`when_related` via
  `input.as_part_id`, `exists: false`, `NoSuchPart`) after `no-such-channel-part`;
  `foreign-as-part` (predicate `architecture_id != input.architecture_id`, `ForeignPart`) after
  `foreign-channel-part`; `as-not-principal` (predicate `kind != Principal`, new error
  `AsNotPrincipal`) after `not-a-channel`. `added` sets `as_part_id`. `ess specify validate
  --strict-requires` (0.99.22) accepted this on a copy of the blocks, no new warning.
- New authored scenario `blocks/scenarios/architecture/link-as-not-principal.yaml`, listed in
  `blocks/ess-inputs.yaml` after `scenarios/architecture/implied-audience-ingress.yaml`: it walks
  the three refusals and the link added with `as` naming a principal part.
- The rule as a gate KPI, as `decision_kind_unknown` was added (commit f37935a1): `as_not_principal`
  in `GATE_KPIS` (`crates/agenticspec-sim/src/check.rs:206-239`, after
  `acts_for_not_principal`) with its `Refusal` variant; an entry in `kpis/catalogue.yaml` (block
  `architecture`, `gate: true`, reads `agentic.architecture.LinkAdded`); `as` among the names
  `unknown_link_parts` reads (`check.rs:1007`) and its row in `design/building-blocks.md:295` and
  `kpis/catalogue.yaml:950`; the text of the architecture pages in
  `crates/agenticspec-docs/src/arch.rs` (the key `as` and the rule) and the rule table of
  `design/building-blocks.md:293-321` with the paragraph after it (`:323-327`, the rules the
  architecture block also refuses); every catalog `result.json` gains the KPI at 0, so
  `task catalog:generate` writes the results and their `sources.sha256`, and
  `crates/agenticspec-sim/tests/cases/replay_base.sha256` is written again
  (`AGENTICSPEC_WRITE_REPLAY_BASE=1`); a change of a simulator source runs `task bundles:generate`
  (`AGENTS.md:248`).
- `agenticspec-patch` writes the key: `as` joins `LINK_FIELDS`
  (`crates/agenticspec-patch/src/lib.rs:51`), which `add_link` (`:741`, refusing at `:743`) and the
  set of a link field
  read, and a set of `as` to null removes it as one of `over` does (`:645`).
- `CHANGELOG.md`, `## [Unreleased]`, Added: one line for R141 (nothing is breaking: every new
  input is optional and a channel with no rule posts as before).

`ess specify validate --strict-requires` (0.99.22) accepted every ESS form above, with R140's
forms, on a copy of the blocks (no warning beyond the tree's), and `scripts/check-layers.sh`
passed on it: `agentic.channel` reads nothing of `agentic.question`.

## Scope

- `blocks/7-collaboration/channel.yaml`: the struct, field, entity, actor, two commands, the
  `PostMessage` inputs and outcomes, errors, events, views, `Participant`'s `may`, the summary.
- `blocks/0-foundation/shared.yaml`: `PostPickId`.
- Authored scenarios under `blocks/scenarios/channel/` (three new) and
  `blocks/scenarios/architecture/link-as-not-principal.yaml`, listed in `blocks/ess-inputs.yaml`.
- `blocks/components.yaml`: `agentic.channel.SetPostingRule` in `accepts.commands`.
- `blocks/settings.yaml`: `audience`.
- `blocks/9-composition/architecture.yaml`: `Link.as_part_id` and its relation, the `AddLink`
  input, its three outcomes and `added`, the error `AsNotPrincipal`.
- `crates/agenticspec-sim/src/check.rs` (and `nest.rs`, which renames a nested part's link ends):
  the `as` key, `as_not_principal` in `GATE_KPIS` and `Refusal`; tests in
  `crates/agenticspec-sim/tests/cases/` (`check.rs`, `check_block_parity.rs`), and
  `crates/agenticspec-sim/tests/cases/replay_base.sha256`.
- `crates/agenticspec-patch/src/lib.rs`: `as` in `LINK_FIELDS`; a test in its crate.
- `kpis/catalogue.yaml`: the entry `as_not_principal`, and `as` in `unknown_link_parts`.
- `crates/agenticspec-docs/src/arch.rs` and `design/building-blocks.md`: the key `as` and the
  rule.
- `CHANGELOG.md`: the Added line.
- Generated, in this order (each task writes only what moved):
  - `task ports:generate`: `blocks/ports.json` (`SetPostingRule` `administration`, `RecordPick`
    `configuration`, the actors' `may`).
  - `task ui:panels`: `ui/views/blocks.ui.yaml`, `ui/views/blocks.model.json`,
    `ui/views/blocks.sources.sha256`, `ui/views/fixtures/`, `ui/views/serve.fixtures.json`.
  - `task ui:derive`: `ui/views/examples/` (the copy of `ports.json`, the contracts, the derived
    UIs, the control-plane UIs that offer the accepted commands).
  - `task generate`: `ui/views/gallery/src/generated/`,
    `ui/views/examples/app/src/{workstation,large-37}/generated/` and
    `crates/agenticstudio/src/generated/architecture/` (`scripts/check-generated.sh`; the last
    reads `blocks/` with roots of `agentic.architecture`).
  - `task operator:build`: `ui/operator/built/` and `ui/operator/built.sources.sha256`, whose
    digest reads `ui/views/gallery/src/generated` (`scripts/operator-app.sh:26`).
  - `task projections:generate`: `architectures/projections/workstation-ingress/` (the
    `PostMessage` inputs and outcomes, the new channel events in the streams).
  - `task catalog:generate`: `website/static/catalog/*/result.json` and their `sources.sha256`
    (the gate KPI; `check.rs`, `nest.rs` and `blocks/settings.yaml` are among the digest's
    sources, `crates/agenticspec-docs/src/results.rs:1-10`).
  - `task bundles:generate`: `bundles/*.yaml` and `bundles/sources.sha256` (its digest reads every
    `.rs` file of the simulator crate and `blocks/ports.json`).
  - `task docs:generate`: `docs/blocks/`, `docs/architectures/`, `docs/catalog/`,
    `docs/kpis-catalogue.md`, `docs/fields/`, `website/static/architectures/`,
    `website/static/catalog/*/` (downloads), `website/static/fields/`, `website/src/generated/`.

## Shared surfaces

This story depends on `story:message-origin-checks` (R140, `depends_on`): R140 lands first, and
this story rebases on it and runs its generators again on top of it. The files both touch:

- `blocks/7-collaboration/channel.yaml`, `PostMessage`: also edited by R140
  (`Participant.principal`, `sender_principal`, the delegation outcomes). Insertion points are
  named under Outcome; everything else of this story is new rows.
- `blocks/ess-inputs.yaml`: this story inserts its channel scenarios after
  `scenarios/channel/queue-post-taken-once.yaml` and its architecture scenario after
  `scenarios/architecture/implied-audience-ingress.yaml`; R140 appends at the end of the list.
- `blocks/scenarios/channel/`: new files of each; this story's callers name R140's `principal:`.
- `blocks/0-foundation/shared.yaml`: R140 adds `ProofCheckId` after `ControlActId`; this story
  adds `PostPickId` after `ProofCheckId`.
- `CHANGELOG.md`, `## [Unreleased]`: one Added line each; R140's `**Breaking:**` entries under
  Changed.
- Generated, written again by this story after its rebase: `blocks/ports.json`, `ui/views/`,
  `ui/operator/built/` and `ui/operator/built.sources.sha256`, `architectures/projections/`,
  `bundles/`, `crates/agenticstudio/src/generated/architecture/`, `docs/` (`docs/blocks/`,
  `docs/architectures/`, `docs/catalog/`) and `website/` (`website/src/generated/`,
  `website/static/architectures/`, `website/static/catalog/`, `website/static/fields/`).

`story:governance-types` gap 5 keeps `TakePost` and `MergeProposal`.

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
   `RecordPick` by A, C, X1, picker A: outcome `not-the-picker`, refused `NotThePicker` (A names
   itself; C's rule names O).
5. Same scenario, 10 `RecordPick` by A, C, X1, picker O: outcome `picker-not-the-caller`, refused
   `NotThePicker` (the picker is not the caller's principal A).
6. Same scenario, 11 `PostMessage` on C by A, from A, act `Inform`, content X1, no pick: refused
   `PickMissing`. Every later `PostMessage` with a pick names `picked_by` O unless it says
   otherwise.
7. Same scenario, 12 the same with pick K2: refused `PickForOtherText`.
8. Same scenario, 13 the same with pick K3: refused `PickForOtherChannel`.
9. Same scenario, 14 the same with pick `...141k9`, never recorded: refused `UnknownPick`.
10. Same scenario, 15 the same with pick K1: outcome `posted`, event `Posted` with `pick_id` K1.
11. Same scenario, 16 the same with pick K1 and `picked_by` A: outcome `pick-by-another`, refused
    `NotThePicker`.
12. Same scenario, 17 `RecordPick` by A, C2, X1, picker A (K4; C2 has no rule yet): outcome
    `picked`; 18 `SetPostingRule` C2, rule `{requires_pick: true, picker: O,
    refuse_unknown_audience: false}`; 19 `Subscribe` C2, party A; 20 `PostMessage` on C2 by A,
    content X1, pick K4, `picked_by` A: outcome `picker-replaced`, refused `NotThePicker` (a pick
    recorded before the rule).
13. Same scenario, 21 `SetPostingRule` C, rule `{requires_pick: true, picker: O2,
    refuse_unknown_audience: false}`, O2 `...141b2`; 22 `PostMessage` on C by A, content X1, pick
    K1: outcome `picker-replaced`, refused `NotThePicker` (a pick by a replaced picker).
14. At the end of `external-post-needs-pick`: the `Posts` view contains a row with `pick_id` K1;
    the `PostPicks` view contains a row K1 with `picked_by` O; the `Channels` row of C has
    `posting_rule.requires_pick: true`.
15. Scenario `unknown-audience` (`blocks/scenarios/channel/unknown-audience.yaml`, on 2026-12-03
    from 10:00:00Z): 1-3 `OpenSharedChannel` by A, `Chat`, `Topic`: no audience (C1), audience
    `Unknown` (C2), audience `Internal` (C3); 4-6 `SetPostingRule` on each, rule `{requires_pick:
    false, refuse_unknown_audience: true}`; 7-9 `Subscribe` A to each; 10 `PostMessage` on C1 by A,
    content X1: refused `AudienceUnknown`.
16. Same scenario, 11 the same on C2: refused `AudienceUnknown`.
17. Same scenario, 12 the same on C3: outcome `posted`.
18. Scenario `post-in-owners-name` (`blocks/scenarios/channel/post-in-owners-name.yaml`, on
    2026-12-03 from 11:00:00Z): 1 `RegisterPrincipal` O `...141b1` (Human); 2 `RegisterPrincipal`
    B `...141c1` (Agent); 3 `GrantDelegation` d1 `...141d1` from O to B, action `Publish`; 4
    `OpenSharedChannel` by O, `Chat`, `Topic` (C); 5 `SetPostingRule` C, rule `{only_for: O,
    requires_pick: false, refuse_unknown_audience: false}`; 6 `Subscribe` C, party O, by O; 7
    `Subscribe` C, party B, by B; 8 `PostMessage` on C by B, from B, content X1, no in_name_of:
    outcome `not-in-that-name`, refused `NotInThatName` (the rule names O).
19. Same scenario, 9 the same with in_name_of O and no delegation: outcome
    `own-name-not-the-callers`, refused `NotInThatName` (O is not the caller's principal B).
20. Same scenario, 10 the same with delegation d1, sender_principal B, in_name_of B: outcome
    `delegated-for-another`, refused `NotInThatName` (d1's delegator is O).
21. Same scenario, 11 the same with delegation d1, sender_principal B, in_name_of O: outcome
    `posted`, event `Posted` with `delegation_id` d1.
22. Same scenario, 12 `PostMessage` on C by O, from O, in_name_of O: outcome `posted`.
23. Scenario `link-as-not-principal`
    (`blocks/scenarios/architecture/link-as-not-principal.yaml`, on 2026-12-03 from 12:00:00Z): 1
    `CreateArchitecture` desk (captured); 2-5 `AddPart` in desk: owner `...141e1` (`Principal`),
    operator `...141e2` (`Agent`), helper `...141e3` (`Agent`), chat `...141e4` (`Channel`,
    setting `kind: operator`); 6 `CreateArchitecture` other; 7 `AddPart` in other: guest
    `...141e5` (`Principal`); 8 `AddLink` in desk from operator to helper, carries `Message`, over
    chat, as `...141ef`, never declared: outcome `no-such-as-part`, refused `NoSuchPart`, no
    `LinkAdded`.
24. Same scenario, 9 the same with as guest: outcome `foreign-as-part`, refused `ForeignPart`, no
    `LinkAdded`.
25. Same scenario, 10 the same with as helper: outcome `as-not-principal`, refused
    `AsNotPrincipal`, no `LinkAdded`.
26. Same scenario, 11 the same with as owner: outcome `added`, event `LinkAdded`; at its end the
    `Reach` view of desk holds exactly one row.
27. `agenticspec sim check` on an architecture whose channel part sets `audience: external`
    reports no refusal; with `audience: everyone` it refuses `setting_invalid` (a case in
    `crates/agenticspec-sim/tests/cases/check.rs`).
28. `sim check` refuses a link with `as` naming no part (`unknown_link_parts`) and one with `as`
    naming an agent part (`as_not_principal`), and accepts `as` naming a principal part (cases in
    `check.rs`); a nested part's link with `as` is renamed like its `over` (`nest.rs`);
    `check_block_parity.rs` names `AddLink`, its outcome `as-not-principal` and `AsNotPrincipal`.
29. `as_not_principal` is a gate KPI: in `GATE_KPIS`, in `kpis/catalogue.yaml` with `gate: true`
    (`task check:kpis` passes), at 0 in every `website/static/catalog/*/result.json`, in the rule
    table of `design/building-blocks.md` and on the architecture pages `arch.rs` writes;
    `crates/agenticspec-sim/tests/cases/replay_base.sha256` matches.
30. A patch (`agenticspec-patch/1`) that adds a link with `as: owner` applies and the written
    document's link has `as: owner`; one that sets a link's `as` to null removes the key (a test
    in `crates/agenticspec-patch`).
31. `blocks/components.yaml` accepts `agentic.channel.SetPostingRule`, `blocks/ports.json` gives it
    the role `administration`, and
    `the_network_component_accepts_every_entry_command_an_export_may_serve` passes.
32. `CHANGELOG.md`, `## [Unreleased]`, Added: a line for R141.
33. Every generator of the Scope ran and the gates it moves pass, with the existing channel
    scenarios unchanged beyond R140's `principal:`: `task check:blocks` (`ess specify validate
    --path blocks --strict-requires`, `task check:layers`, `task check:kpis`, the conformance suite
    with the authored scenarios), `task check:fields`, `task check:ports`, `task check:ui`,
    `task check:generated`, `task check:operator`, `task check:projections`, `task check:bundles`
    and `task check:docs`, which refuses a catalog `result.json` whose `sources.sha256` no longer
    matches (the catalog results check; `task slow:catalog` reruns them in the slow lane).
34. The test step: no test over 60 s, the step within 120 s.

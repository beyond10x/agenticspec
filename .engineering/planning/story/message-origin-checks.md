---
format: aep.planning-md/3
id: story:message-origin-checks
kind: story
status: implemented
title: A message's delegation, proof and read turn are checked
relations:
- decomposes: epic:building-blocks
- informed_by: story:governance-types
scope:
- confidence: cited
  path: CHANGELOG.md
- confidence: inferred
  path: architectures/projections
- confidence: cited
  path: blocks/0-foundation/shared.yaml
- confidence: cited
  path: blocks/7-collaboration/channel.yaml
- confidence: cited
  path: blocks/ess-inputs.yaml
- confidence: inferred
  path: blocks/ports.json
- confidence: cited
  path: blocks/scenarios/channel
- confidence: inferred
  path: bundles
- confidence: inferred
  path: crates/agenticspec-sim/tests/cases/ports-expected.yaml
- confidence: inferred
  path: crates/agenticspec-sim/tests/cases/ports.rs
- confidence: inferred
  path: crates/agenticstudio/src/generated/architecture
- confidence: cited
  path: design/architecture-runtime.md
- confidence: inferred
  path: docs/architectures
- confidence: inferred
  path: docs/blocks/0-foundation/shared.md
- confidence: inferred
  path: docs/blocks/1-principals/principal.md
- confidence: inferred
  path: docs/blocks/7-collaboration/channel.md
- confidence: inferred
  path: docs/blocks/index.md
- confidence: inferred
  path: docs/catalog
- confidence: cited
  path: docs/contract.md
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
  path: website/static/fields/coding/auto-merger.contract.yaml
revision: 13
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T23:00:37Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-30T15:11:56Z", actor: "human:operator", revision: 12}
- {from: "active", to: "implemented", at: "2026-11-30T17:20:45Z", actor: "human:operator", revision: 13, decided_on: {"recorded":{"test_result":1}}}
---
## Problem

R140 (adopter's R5, G34, G8): an adopter modelling an operations setup, read against main
658f9d7. A message that says it is proven or sent under a delegation is recorded as such without
any check, and the turn that "read" it is taken from the caller. Example: a peer session sends a
message with `proof: ClientRecord` and the operator's delegation id; it is recorded as the owner's.

Read again on batch r (R148-R152, R154-R158 merged):

- `proof` and `delegation_id` are unchecked inputs of `SendMessage` and `PostMessage`
  (`blocks/7-collaboration/channel.yaml:1014-1017`, `:1373-1376`, stored at `:1074-1075`,
  `:1447-1448`); `Proof` is UNMAPPED (`:67-78`).
- `MarkRead` stores `received_in_turn: input.turn_id` with no check (`:1130-1132`, `:1152`).
- Landed and kept: an Operator channel's delegation is checked to exist and to come from its owner
  (`OpenChannel` `unknown-delegation`, `delegation-not-from-owner`, `:812-830`, scenario
  `blocks/scenarios/channel/operator-channel-owner.yaml`); a decision kind names the proof its
  answers need (`blocks/7-collaboration/question.yaml:81-83`). Batch r (R151) added `ControlAct`,
  `RecordControlAct` and the online window to `channel.yaml` and touches nothing of this story.

The blocker this story was parked on, `ess-blocker:caller-in-related-guard`, refuses a caller
attribute inside a `when_related` guard (ESS-COMMAND-003, confirmed on 0.99.22 with
`delegate != caller.principal`). The channel block already works around it for the sender: the
input `from` is matched to `caller.party`, then to the channel's parties (`:993-995`). The same
two steps state the delegate and the turn once the caller's credential names its principal and
its session in their own identifier types. The rest stays behind the blocker (below).

The open `blocks` edge from `ess-blocker:caller-in-related-guard` to this story is kept: it stops
only the parts listed under "Not in this story", which stay UNMAPPED until it clears. Everything
under Outcome is stated without the blocked guard and does not wait on it.

A proof that counts only once a verifier attested it is `story:governance-types` gap 7; this
story names its record and takes the two checks that gap does not.

## Outcome

The caller's principal, on the credential:

- The `Participant` actor gains the attribute `principal: agentic.shared.PrincipalId`: the
  principal the party is, or the principal its session acts for. Every authored scenario under
  `blocks/scenarios/channel/` names it on each `Participant` caller.

A delegation names the caller as its delegate (`SendMessage` and `PostMessage` alike):

- New input `sender_principal: Optional<agentic.shared.PrincipalId>`.
- Outcomes, in this declared order:
  - `delegate-unnamed` after `not-the-sender`: input-only `when:` over
    `all: [defined(delegation_id), any: [not defined(sender_principal), sender_principal !=
    caller.principal]]`, new error `NotTheDelegate`;
  - `unknown-delegation` right after `unknown-channel` (ESS answers a missing row first,
    ESS-COMMAND-004): `when_related` via `input.delegation_id`, `exists: false`, the existing error
    `UnknownDelegation`;
  - `not-the-delegate` after `channel-closed`: `when_related` via `input.delegation_id`, predicate
    `delegate != input.sender_principal`, `NotTheDelegate`;
  - `delegation-not-active` next: predicate `state != Active`, new error `DelegationNotActive`.

A turn of the reading session:

- New actor `ReadingSession` (attributes `party: agentic.channel.PartyId`, `session:
  agentic.shared.HarnessSessionId`), may `MarkReadInTurn`.
- New command `MarkReadInTurn` (inputs `message_id`, `reader`, `reader_session:
  agentic.shared.HarnessSessionId`, `turn_id: agentic.shared.TurnId`), outcomes in this order:
  `reader-not-the-caller` (`reader != caller.party`, `NotTheRecipient`); `session-not-the-callers`
  (`reader_session != caller.session`, new error `TurnNotTheReaders`); `unknown` (message);
  `not-the-recipient` (`to != input.reader`); `unknown-turn` (`when_related` via `input.turn_id`,
  `exists: false`, new error `UnknownTurn`); `turn-not-the-readers` (predicate
  `harness_session_id != input.reader_session`, `TurnNotTheReaders`); `read` (moves
  `Message.read`, sets `read_at` and `received_in_turn: input.turn_id`, emits the existing
  `MessageRead` with `message_id` and `turn_id: input.turn_id`); `wrong-state`.
- `MarkRead` loses its `turn_id` input and stops setting `received_in_turn`. A turn is recorded
  only through `MarkReadInTurn`.
- One read event: `MessageRead` keeps its fields (`message_id`, `turn_id:
  Optional<TurnId>`, `channel.yaml:1937-1940`) and both read commands emit it, as `CloseChannel`
  and `CloseSharedChannel` both emit `ChannelClosed`. `MarkRead`'s payload maps `turn_id:
  {subject: received_in_turn}`, absent on every message it reads (only `MarkReadInTurn` sets that
  field, and both leave `Delivered`): ESS 0.99.22 refuses a payload that leaves an event field
  without a source (`missing_declaration`, checked on a copy of the blocks). So the KPIs
  `request_actioned_share` and `inform_unactioned_share` (`kpis/catalogue.yaml:632`, `:644`) and
  the live feeds of `ui/views/blocks.ui.yaml` that refetch on `MessageRead` see every read,
  in a turn or not, and `kpis/catalogue.yaml` is not changed. No event `MessageReadInTurn`.
- The `Messages` view gains `received_in_turn`.

A proof, checked:

- New identity `agentic.shared.ProofCheckId`; new entity `agentic.channel.ProofCheck`
  (`message_id: Optional<MessageId>`, `post_id: Optional<PostId>`, `proof: Proof`, `marks:
  List<agentic.shared.Name>`, `checked_by: PrincipalId`, `checked_at`), relations `references`
  `Message`, `Post` and `agentic.principal.Principal` (via `checked_by`), lifecycle `Recorded`.
- New actor `Verifier` (attribute `principal: PrincipalId`), may `RecordProofCheck`.
- New command `RecordProofCheck` (inputs `message_id`, `post_id`, `proof`, `marks`), outcomes in
  this order: `names-neither` and `names-both` (input-only, new error `ProofCheckNamesOne`);
  `unknown-message`, `unknown-post` (`exists: false`, the existing `UnknownMessage`,
  `UnknownPost`); `message-claims-other`, `post-claims-other` (predicate
  `any: [not defined(proof), proof != input.proof]`, new error `ProofNotClaimed`); `checked`
  (sets `checked_by: {caller: principal}`, emits `ProofChecked`).
- New view `ProofChecks` (every field). The summary of `Message.proof` and `Post.proof` says the
  proof is the sender's claim, shown only by a `ProofCheck` of it.

`ess specify validate --strict-requires` (0.99.22) accepted every form above on a copy of the
blocks, with the 11 channel scenarios given `principal:` (no new warning against the tree), and
`scripts/check-layers.sh` passed on it (`agentic.channel` adds edges to layer 1 and 4 only). The
read forms (`MarkRead` without `turn_id`, its payload from the row, `MarkReadInTurn` emitting
`MessageRead`) were checked again on a copy in this revision: no new warning; the only refusals
were the 11 scenarios' callers without `principal:`.

Breaking, for a caller of the channel block (each a `**Breaking:**` entry in `CHANGELOG.md`):

- Every `Participant` credential names the required attribute `principal`.
- `MarkRead` no longer takes `turn_id` and no longer records `received_in_turn`; its
  `MessageRead` carries no `turn_id`. A reader that named its turn calls `MarkReadInTurn` as a
  `ReadingSession`.
- `SendMessage` and `PostMessage` refuse a `delegation_id` unless `sender_principal` names the
  caller's principal and the delegation's delegate, and refuse an unknown or inactive delegation;
  before, any delegation id was recorded unchecked.

The channel protocol changes: `MarkReadInTurn` is a second edge from `Delivered` to `Read`, so
the derived protocol of the port `channel.message` (`ports-expected.yaml:32`, now `SendMessage
(MarkDelivered MarkRead? | MarkLost)`) gains it; expected `SendMessage (MarkDelivered (MarkRead |
MarkReadInTurn)? | MarkLost)` (`contract/protocol.rs` writes alternatives sorted), the exact
string being what `task ports:generate` writes. `MarkReadInTurn` takes the role `report` and
`RecordProofCheck` (it creates) `configuration` (`contract/ports.rs:978-990`), so neither joins
`accepts` of `blocks/components.yaml`.

## Scope

- `blocks/7-collaboration/channel.yaml`: the actor attribute, two actors, inputs, outcomes,
  errors, the entity, two commands, the event `ProofChecked`, `MarkRead`'s payload, a view and its
  field, the block summary.
- `blocks/0-foundation/shared.yaml`: `ProofCheckId`.
- Authored scenarios under `blocks/scenarios/channel/`: three new, and `principal:` added to the
  `Participant` callers of the 11 existing ones (`click-joins-run`, `close-channel-refusals`,
  `event-cursor-expired`, `event-published-not-sent`, `event-queue-taken-once`,
  `event-topic-fan-out`, `online-window-absent`, `online-window-refused`, `online-window-stored`,
  `operator-channel-owner`, `queue-post-taken-once`).
- `blocks/ess-inputs.yaml`: the three new scenarios, appended at the end of the list.
- `CHANGELOG.md`, `## [Unreleased]`: one line under Added (R140) and the three `**Breaking:**`
  entries above under Changed.
- The readers of the old channel protocol string, written by hand:
  `crates/agenticspec-sim/tests/cases/ports-expected.yaml:32`,
  `crates/agenticspec-sim/tests/cases/ports.rs:555-558`
  (`the_committed_channel_ports_may_rest_delivered_and_posted`),
  `design/architecture-runtime.md:82` (the row of `channel.deliver`) and `docs/contract.md:103`
  (the example of a protocol).
- Generated, in this order (each task writes only what moved):
  - `task ports:generate`: `blocks/ports.json` (the protocol, `MarkReadInTurn`'s role, the actors'
    `may`).
  - `task ui:panels`: `ui/views/blocks.ui.yaml`, `ui/views/blocks.model.json`,
    `ui/views/blocks.sources.sha256`, `ui/views/fixtures/`, `ui/views/serve.fixtures.json`.
  - `task ui:derive`: `ui/views/examples/ports.json` (a copy of `blocks/ports.json`),
    `ui/views/examples/*.contract.yaml` (the protocol in `workstation` and
    `workstation-ingress`), the derived `*.ui.yaml` with their fixtures, layouts and digests.
  - `task generate`: `ui/views/gallery/src/generated/`,
    `ui/views/examples/app/src/{workstation,large-37}/generated/` and
    `crates/agenticstudio/src/generated/architecture/` (`scripts/check-generated.sh`; the last
    reads `blocks/`, and its `source_digest` covers every block file, so a channel change writes
    it again, as commit ed5c12ec did).
  - `task operator:build`: `ui/operator/built/` and `ui/operator/built.sources.sha256`, whose
    digest reads `ui/views/gallery/src/generated` (`scripts/operator-app.sh:26`).
  - `task projections:generate`: `architectures/projections/workstation-ingress/` (the inputs and
    outcomes of `SendMessage` in `user.openapi.yaml`, the channel events of `*.streams.yaml`).
  - `task bundles:generate`: `bundles/sources.sha256` (its digest reads `blocks/ports.json`) and
    the bundles that carry the protocol (`author-reviewer.local`, `workstation.local`,
    `workstation.split`, `workstation.operator-ui`) or list channel events as feeds
    (`shared-board.local` and the like).
  - `task docs:generate`: `docs/blocks/7-collaboration/channel.md`,
    `docs/blocks/0-foundation/shared.md`, `docs/blocks/index.md` (the counts of entities,
    commands and events), `docs/blocks/1-principals/principal.md` (the count of the channel
    block's references to it, which `ProofCheck`'s relation to `agentic.principal.Principal`
    raises), `docs/architectures/`, `docs/catalog/`,
    `website/static/architectures/*.contract.yaml`, `website/static/catalog/*/*.contract.yaml`,
    `website/static/fields/coding/auto-merger.contract.yaml` (its `ports_digest`, a digest of
    `blocks/ports.json`), `website/src/generated/`.
  - Not `task catalog:generate`: no input of a catalog result's digest changes (no simulator
    source, no part kind or `carries` value, no setting).

## Shared surfaces

`story:posting-rules` (R141) depends on this story (`depends_on`): this story lands first, and
R141 rebases on it and runs its generators again on top of it. The files both touch:

- `blocks/7-collaboration/channel.yaml`, `PostMessage`: R141 reads `Participant.principal` and
  adds `pick_id`, `in_name_of` and `picked_by` after this story's `sender_principal`, its
  `own-name-not-the-callers` after `delegate-unnamed`, its `unknown-pick` after
  `unknown-delegation`, and its rule outcomes after `entry-too-long`, which follows this story's
  `delegation-not-active`.
- `blocks/ess-inputs.yaml`: this story appends at the end of the list; R141 inserts after
  `scenarios/channel/queue-post-taken-once.yaml`.
- `blocks/scenarios/channel/`: new files of each; R141's callers name this story's `principal:`.
- `blocks/0-foundation/shared.yaml`: this story adds `ProofCheckId` after `ControlActId`; R141
  adds `PostPickId` after `ProofCheckId`.
- `CHANGELOG.md`, `## [Unreleased]`: one Added line each; this story's three `**Breaking:**`
  entries under Changed.
- Generated, written again by R141 after its rebase: `blocks/ports.json`, `ui/views/`,
  `ui/operator/built/` and `ui/operator/built.sources.sha256`, `architectures/projections/`,
  `bundles/`, `crates/agenticstudio/src/generated/architecture/`, `docs/` (`docs/blocks/`,
  `docs/architectures/`, `docs/catalog/`) and `website/` (`website/src/generated/`,
  `website/static/architectures/`, `website/static/catalog/`, `website/static/fields/`).

`story:governance-types` gap 7 (a command that refuses an unattested message) reads the
`ProofCheck` this story adds; it does not edit these outcomes.

## Not in this story

- That the credential's `principal` is the party's own principal, or the one its session acts for
  (`ess-blocker:caller-in-related-guard`): it compares `caller.party`, a `PartyId`, with a
  `PrincipalId`, or reads the session's `principal_id` with a caller attribute in a related-row
  guard. The credential states it; the block marks it UNMAPPED at the actor.
- That an Operator channel's delegate is its other party (`channel.yaml:152-158`,
  `ess-blocker:caller-in-related-guard`): the peer's principal is bound to no credential, and the
  peer is a `PartyId`. Stays UNMAPPED there.
- Which delegated action covers sending or posting: `DelegatedAction` has no such act, and the
  action is not checked.
- A proof check of an answer: `agentic.question` reads this block, so a `ProofCheck` naming a
  `QuestionId` would close a layer-7 cycle (`scripts/check-layers.sh` rule 5). An answer's check
  belongs to `question.yaml`; not an ESS limit.
- A command that refuses a message or post with no `ProofCheck`: `story:governance-types` gap 7.

## Acceptance

ESS checks a scenario's views once, after its whole timeline. A step item below is that step's
outcome, error or event; a view item holds at the end of its scenario. Each `Participant` caller
names `party`, `party_kind` and `principal` (the same id for a principal party).

1. Scenario `delegation-not-the-callers` (`blocks/scenarios/channel/delegation-not-the-callers.yaml`,
   on 2026-12-02 from 09:00:00Z): 1-3 `RegisterPrincipal` O `00000000-0000-4000-8000-0000000140a1`
   (Human), D `...140a2` (Agent), P `...140a3` (Agent); 4 `GrantDelegation` d1 `...140d1` from O to
   D, action `Publish`; 5 `GrantDelegation` d2 `...140d2` from O to D, `Publish`; 6
   `RevokeDelegation` d2 by O; 7 `OpenChannel` by D, kind `AgentMessage`, peer P (`Principal`),
   ordered true, may_lose false (channel C, captured); 8 `SendMessage` on C by P, from P to D, act
   `Inform`, content `{digest: sha256-owner-note, length: 120, class: message}`, delegation d1,
   sender_principal P; step 8: outcome `not-the-delegate`, refused `NotTheDelegate` (the
   caller names itself; d1's delegate is D).
2. Same scenario, 9 the same send with sender_principal D: outcome `delegate-unnamed`, refused
   `NotTheDelegate` (sender_principal is not the caller's principal P).
3. Same scenario, 10 the same send with no sender_principal: outcome `delegate-unnamed`, refused
   `NotTheDelegate`.
4. Same scenario, 11 `SendMessage` on C by D, from D to P, delegation d2, sender_principal D:
   refused `DelegationNotActive`.
5. Same scenario, 12 the same send with delegation `...140d9`, never granted: refused
   `UnknownDelegation`.
6. Same scenario, 13 the same send with delegation d1: outcome `sent`, event `MessageSent` with
   `delegation_id` d1.
7. Same scenario, 14 `OpenSharedChannel` by D, kind `AgentMessage`, distribution `Topic` (channel
   T, captured); 15 `Subscribe` T, party P, by P; 16 `PostMessage` on T by P, from P, act `Inform`,
   delegation d1, sender_principal P: outcome `not-the-delegate`, refused `NotTheDelegate`.
8. Same scenario, 17 `Subscribe` T, party D, by D; 18 `PostMessage` on T by D, from D, delegation
   d1, sender_principal D: outcome `posted`, event `Posted` with `delegation_id` d1.
9. At the end of `delegation-not-the-callers`: the `Messages` view holds exactly one row, from D
   with `delegation_id` d1.
10. Scenario `read-in-another-turn` (`blocks/scenarios/channel/read-in-another-turn.yaml`): steps
    1-7 are steps 1-7 of `blocks/scenarios/harness/restart-lineage.yaml` (on 2026-11-27 from
    09:00:00Z: principal `...07a1`, sessions S `...07d1` and S' `...07d2` open). Then 8
    `RecordTurn` T' `...140e2` in S'; 9 `RecordTurn` T `...140e1` in S; 10 `OpenChannel` by party
    `...140b1` (`Principal`), kind `AgentMessage`, peer S (`Session`) (channel C); 11 `SendMessage`
    on C from `...140b1` to S, act `Request` (message M, captured); 12 `MarkDelivered` M; 13
    `MarkReadInTurn` M, actor `ReadingSession`, caller `{party: S, session: S}`, reader S,
    reader_session S, turn T': outcome `turn-not-the-readers`, refused `TurnNotTheReaders` (T' is
    a turn of S').
11. Same scenario, 14 the same with reader_session S', turn T': outcome `session-not-the-callers`,
    refused `TurnNotTheReaders` (S' is not the caller's session S).
12. Same scenario, 15 the same with reader_session S, turn `...140e9`, never recorded: refused
    `UnknownTurn`.
13. Same scenario, 16 the same with reader_session S, turn T: outcome `read`, event
    `MessageRead` with `message_id` M and `turn_id` T; no other event.
14. Same scenario, 17 `SendMessage` on C from `...140b1` to S, act `Inform` (message M2,
    captured); 18 `MarkDelivered` M2; 19 `MarkRead` M2, actor `Participant`, caller `{party: S,
    party_kind: Session, principal: ...07a1}`, reader S, no `turn_id` input: outcome `read`, event
    `MessageRead` with `message_id` M2.
15. At the end of `read-in-another-turn`: the `Messages` row of M has `received_in_turn` T and
    state `Read`; the row of M2 has state `Read`.
16. One read event: `blocks/7-collaboration/channel.yaml` declares no `MessageReadInTurn`, and
    `kpis/catalogue.yaml` is unchanged: `request_actioned_share` and `inform_unactioned_share`
    (`:632`, `:644`) still read `MessageRead`, which steps 16 and 19 above emit; `task check:kpis`
    passes.
17. Scenario `proof-checked` (`blocks/scenarios/channel/proof-checked.yaml`, on 2026-12-02 from
    10:00:00Z): 1 `OpenChannel` by `...140b1`, peer `...140b2` (`Principal`), kind
    `AgentMessage` (C); 2 `SendMessage` on C, proof `ClientRecord` (M1); 3 `SendMessage` on C, no
    proof (M2); 4 `OpenSharedChannel` by `...140b1`, `Topic` (T); 5 `Subscribe` T, party
    `...140b1`; 6 `PostMessage` on T, proof `Passkey` (P1); 7 `RecordProofCheck`, actor
    `Verifier`, caller principal `...140c1`, message M1, proof `ClientRecord`, marks `[user_id,
    client_msg_id]`: outcome `checked`, event `ProofChecked` with `message_id` M1.
18. Same scenario, 8 message M1, proof `Passkey`: outcome `message-claims-other`, refused
    `ProofNotClaimed`.
19. Same scenario, 9 message M2, proof `ClientRecord`: outcome `message-claims-other`, refused
    `ProofNotClaimed`.
20. Same scenario, 10 neither message nor post: outcome `names-neither`, refused
    `ProofCheckNamesOne`.
21. Same scenario, 11 message M1 and post P1: outcome `names-both`, refused `ProofCheckNamesOne`.
22. Same scenario, 12 message `...140f9`, never sent: refused `UnknownMessage`.
23. Same scenario, 13 post P1, proof `Passkey`, marks `[passkey]`: outcome `checked`.
24. Same scenario, 14 post `...140f8`, never posted, proof `Passkey`: outcome `unknown-post`,
    refused `UnknownPost`.
25. Same scenario, 15 post P1, proof `ClientRecord`: outcome `post-claims-other`, refused
    `ProofNotClaimed`.
26. At the end of `proof-checked`: the `ProofChecks` view contains a row with `message_id` M1,
    `proof: ClientRecord`, `checked_by` `...140c1`, and a row with `post_id` P1.
27. The 11 existing channel scenarios pass with `principal:` added to each `Participant` caller
    and nothing else changed.
28. The new channel protocol is read everywhere: `ports-expected.yaml` and the assertion of
    `ports.rs` (`:555-558`) hold the string `task ports:generate` writes into `blocks/ports.json`
    for `channel.message`; `design/architecture-runtime.md:82` and `docs/contract.md:103` show it;
    and the readers of the channel block's string hold the old one nowhere: `grep -rnE
    'MarkDelivered MarkRead\? \\?\| MarkLost' blocks bundles ui/views website docs design
    architectures crates/agenticspec-sim/tests/cases/ports-expected.yaml` finds nothing (the
    pattern also matches the `\|` of a markdown table cell).
    `crates/agenticspec-sim/tests/cases/ports.rs` is left out of that grep: its unit tests `a_protocol_prints_parses_and_matches_its_traces`
    and `the_comparison_names_each_difference_and_nothing_else` (`:280`, `:459`, `:467`) test
    protocol code with made-up strings and keep them; its reader of the block's string,
    `the_committed_channel_ports_may_rest_delivered_and_posted`, holds the new one (above).
29. `CHANGELOG.md`, `## [Unreleased]`: an Added line for R140 and, under Changed, the three
    `**Breaking:**` entries of the Outcome (the credential's `principal`; `MarkRead` without
    `turn_id`; `SendMessage` and `PostMessage` refusing an unchecked delegation), each naming
    R140.
30. Every generator of the Scope ran and the gates it moves pass: `task check:blocks` (`ess
    specify validate --path blocks --strict-requires`, `task check:layers`, `task check:kpis`,
    the conformance suite with the authored scenarios), `task check:fields`, `task check:ports`,
    `task check:ui`, `task check:generated`, `task check:operator`, `task check:projections`,
    `task check:bundles` and `task check:docs`.
31. The test step: no test over 60 s, the step within 120 s.

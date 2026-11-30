---
format: aep.planning-md/3
id: story:caller-checks-in-related-guards
kind: story
status: active
title: 'Caller checks in related-row guards: a sender''s session, an Operator channel''s parties, a posting role'
summary: Build with ess/39 what ess-blocker:caller-in-related-guard stopped in R140 and R141
relations:
- depends_on: story:ess-pin-and-synthesis-time
- decomposes: epic:building-blocks
- informed_by: story:message-origin-checks
- informed_by: story:posting-rules
scope:
- confidence: cited
  path: CHANGELOG.md
- confidence: inferred
  path: architectures/projections
- confidence: cited
  path: blocks/1-principals/delegation.yaml
- confidence: cited
  path: blocks/3-capability/store.yaml
- confidence: cited
  path: blocks/4-agent/harness.yaml
- confidence: cited
  path: blocks/7-collaboration/channel.yaml
- confidence: cited
  path: blocks/7-collaboration/trigger.yaml
- confidence: cited
  path: blocks/8-place/resource.yaml
- confidence: cited
  path: blocks/9-composition/deployment.yaml
- confidence: cited
  path: blocks/ess-inputs.yaml
- confidence: inferred
  path: blocks/ports.json
- confidence: inferred
  path: blocks/scenarios
- confidence: cited
  path: blocks/scenarios/channel
- confidence: cited
  path: blocks/system.yaml
- confidence: inferred
  path: bundles
- confidence: inferred
  path: crates/agenticstudio/src/generated/architecture
- confidence: inferred
  path: docs/architectures
- confidence: inferred
  path: docs/blocks
- confidence: inferred
  path: docs/catalog
- confidence: cited
  path: docs/packs/source-control/change.md
- confidence: cited
  path: docs/packs/tracking/queue.md
- confidence: cited
  path: packs/source-control/blocks/change.yaml
- confidence: inferred
  path: packs/source-control/scenarios
- confidence: cited
  path: packs/system.yaml
- confidence: cited
  path: packs/tracking/blocks/queue.yaml
- confidence: inferred
  path: packs/tracking/scenarios
- confidence: inferred
  path: ui/operator/built
- confidence: inferred
  path: ui/operator/built.sources.sha256
- confidence: inferred
  path: ui/views
- confidence: inferred
  path: website/src/generated
- confidence: inferred
  path: website/static
revision: 7
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T21:04:20Z", actor: "human:operator", revision: 6}
- {from: "proposed", to: "active", at: "2026-11-30T21:04:20Z", actor: "human:operator", revision: 7}
---
## Problem

`ess-blocker:caller-in-related-guard` stopped parts of `story:message-origin-checks` (R140) and
`story:posting-rules` (R141): ESS read no caller attribute inside a related-row guard
(ESS-COMMAND-003). Both stories landed the rest and marked these parts UNMAPPED:

- R140: that the credential's `principal` is the party's own principal, or the one its session
  acts for (`blocks/7-collaboration/channel.yaml:692-696`).
- R140: that an Operator channel's delegate is its other party (`channel.yaml:188-191`).
- R141: `RoleNotAllowed`, a channel only one agent role posts to (`channel.yaml:130-133`).
- R141: that the credential's `principal` is the party's own, as in R140.

ESS 0.99.25 opens format `ess/39`: a `when_related` predicate and each element of its `all:`, and
a row set's `where:`, compare `caller.<attribute>` with `==` or `!=` against a field of the same
declared type (ess `website/docs/reference/predicates.md:29-30`,
`website/docs/reference/spec-versions.md:82`, `website/docs/guides/specify/values-and-views.md:311-336`,
`docs/design/caller-values.md:46`, `:74-98`, `docs/design/language-grids.md:25-26`). A refusal
such a guard decides answers `403` in the generated contract (`caller-values.md:134`,
`spec-versions.md:82`; ess tag 0.99.25).

It does not compare two identifier types: a caller attribute is compared with a field of its own
type only (`caller-values.md:56-64`, `values-and-views.md:306`). Checked on 0.99.25:
`delegate != caller.party` is refused as `type_mismatch` ("a caller attribute is compared with a
field of its own type"). A party is an `agentic.channel.PartyId`; a principal an
`agentic.shared.PrincipalId`; a session an `agentic.shared.HarnessSessionId`.

Raising `blocks/system.yaml` and `packs/system.yaml` to `ess/39` needs a release that reads it,
which `story:ess-pin-and-synthesis-time` brings (0.99.26). From `ess/38` a comparison over an
`Optional` stored field with no `defined(<field>)` beside it is refused instead of warned (ess
CHANGELOG 0.99.18, `CHANGELOG.md:112` at tag 0.99.25): with the header at `ess/39` and nothing
else changed, 0.99.25 refuses 16 guards of `blocks/` and 19 of the whole system.

## Outcome

### The format raise

`blocks/system.yaml` and `packs/system.yaml` declare `format: ess/39`. Each guard that the raise
refuses gets its presence test, keeping today's answer for a row that holds the field and stating
the absent case (proposed reading; an authored scenario walks the absent case where none does):

| Guard | File | Absent field |
|---|---|---|
| `CloseChannel` `not-a-party` | `blocks/7-collaboration/channel.yaml:1181` | `any: [not defined(party_b), party_b != caller.party]` beside `party_a != caller.party` |
| `SendMessage` `sender-not-a-party`, `recipient-not-a-party` | `channel.yaml:1311`, `:1320` | as above, over `input.from` and `input.to` |
| `PostMessage` `entry-too-long` (5 comparisons) | `channel.yaml:1820-1824` | `defined(entry_limits)`: no limits, no length refusal |
| `ActUnderDelegation` `past-expiry` | `blocks/1-principals/delegation.yaml:544` | `all: [defined(expires_at), …]`: never past |
| `ExpireDelegation` `not-yet-expired` | `delegation.yaml:481` | `any: [not defined(expires_at), …]`: never expires |
| `RevokeDelegation` `revoked`, `affects:` filter | `delegation.yaml:450` | `defined(parent_delegation_id)` |
| `ExpireRecord` `not-yet` | `blocks/3-capability/store.yaml:790` | `any: [not defined(expires_at), …]` |
| `ExpireClaim` `limit-not-reached` | `blocks/8-place/resource.yaml:619` | `any: [not defined(held_until), …]` |
| `EndSession` `ended`, `affects:` filter | `blocks/4-agent/harness.yaml:1478` | `defined(parent_session_id)` |
| `DisableSchedule` `disabled`, `affects:` filter | `blocks/7-collaboration/trigger.yaml:543` | `defined(schedule_id)` |
| `RequestDeployment` `promotion-changes-revision` | `blocks/9-composition/deployment.yaml:1029` | `any: [not defined(revision_id), …]` |
| `MergeChangeRequest` `approval-for-other-head` | `packs/source-control/blocks/change.yaml:851` | `all: [defined(approved_head), …]`: `not-approved` answers absent first |
| `Release`, `Finish` `not-the-claimer` | `packs/tracking/blocks/queue.yaml:380`, `:420` | `all: [defined(claimed_by), …]`: `not-claimed` answers first |

`spec/` and `studio/` stay at `ess/37`.

### A sender's session acts for the caller's principal (R140, R141)

The ESS form: `when_related: {via: input.sender_session, predicate: principal_id != caller.principal}`
(`predicates.md:29`), with the session named by the credential as `MarkReadInTurn`'s
`ReadingSession` names it.

- `agentic.channel.Participant` gains the attribute `session:
  Optional<agentic.shared.HarnessSessionId>`, the session the party is; absent for a principal
  party. Existing scenarios name it nowhere and stay valid (checked).
- `SendMessage` and `PostMessage` gain the input `sender_session:
  Optional<agentic.shared.HarnessSessionId>`.
- Outcomes of both, in this declared order:
  - `session-not-the-callers` after `delegate-unnamed`: input-only `when: all:
    [defined(sender_session), sender_session != caller.session]`, the existing `NotTheSender`;
  - `unknown-session` after `unknown-delegation` (`unknown-pick` on `PostMessage`): `when_related`
    via `input.sender_session`, `exists: false`, new error `UnknownSession`;
  - `session-of-another-principal`: `when_related` via `input.sender_session`, predicate
    `principal_id != caller.principal`, new error `NotTheSessionsPrincipal`; on `SendMessage` after
    `channel-closed` and the new `session-unnamed`, on `PostMessage` after `picker-replaced`.
- A session party names its session:
  - `SendMessage` `session-unnamed`, after `channel-closed`: via `input.channel_id`, predicate
    `any: [all: [party_a == input.from, party_a_kind == Session, not defined(input.sender_session)],
    all: [defined(party_b), party_b == input.from, defined(party_b_kind), party_b_kind == Session,
    not defined(input.sender_session)]]`, new error `SessionUnnamed`;
  - `PostMessage` `post-session-unnamed`, after `not-subscribed`: `when: not
    defined(sender_session)` beside the row set `{entity: agentic.channel.Subscription, where: all:
    [channel_id == input.channel_id, party == input.from, party_kind == Session, state == Active],
    exists: true}`, `SessionUnnamed`.

Still UNMAPPED: that the credential's `party` is its `session`, and that a principal party's
`party` is its `principal`. Both compare two identifier types, which `ess/39` does not; the
credential states them. The actor's note at `channel.yaml:692-696` says so and names the release.

### An Operator channel's other party is its delegate (R140)

The ESS form: `caller.principal` against the delegation's `delegator` and `delegate` at open, and
against fields the channel copies from the delegation at open (`sets:` from a related row,
`language-grids.md:33`).

- `agentic.channel.Channel` gains `delegate: Optional<PrincipalId>` and `opener_principal:
  Optional<PrincipalId>`, each with a `references` relation to `agentic.principal.Principal`
  (without it 0.99.25 warns ESS-ENTITY-019); the `Channels` view gains both.
- `OpenChannel`:
  - `opener-not-owner-or-delegate` after `delegation-not-from-owner`: `when: kind == Operator` and
    `when_related` via `input.delegation_id`, predicate `all: [delegator != caller.principal,
    delegate != caller.principal]`, new error `NotAnOperatorParty`;
  - `opened` sets `delegate: {related: {via: input.delegation_id, field: delegate}}` and
    `opener_principal: {caller: principal}`.
- `SendMessage`, after `session-of-another-principal`:
  - `not-an-operator-party`: via `input.channel_id`, predicate `all: [kind == Operator,
    defined(owner), defined(delegate), owner != caller.principal, delegate != caller.principal]`,
    `NotAnOperatorParty`;
  - `operator-peer-is-the-opener`: via `input.channel_id`, predicate `all: [kind == Operator,
    defined(party_b), party_b == input.from, defined(opener_principal), opener_principal ==
    caller.principal]`, `NotAnOperatorParty`.

So the opener is the owner or the delegate, every sender is one of the two, and the peer is the
one the opener is not: the peer of an owner's Operator channel sends only as its delegate. That
the `peer` named at open is the delegate is still not compared there (a `PartyId` with a
`PrincipalId`); it holds from the peer's first send.

### A channel only one agent role posts to (R141)

The ESS form: the caller's session row held to the caller (`principal_id != caller.principal`,
above); the role reaches the rule through inputs matched to one row each, as R140 matches
`sender_principal` and R141 `picked_by`. A role is `AgentRevision.role`, an
`agentic.shared.Name` (`blocks/4-agent/agent.yaml:118-120`), reached from the session's
`agent_revision_id`.

- `agentic.channel.PostingRule` gains `role: Optional<agentic.shared.Name>`: the agent role whose
  sessions alone post. `SetPostingRule` sets it with the rule.
- `PostMessage` gains the inputs `sender_revision: Optional<agentic.shared.AgentRevisionId>` and
  `sender_role: Optional<agentic.shared.Name>`.
- Outcomes:
  - `unknown-revision` after `unknown-session`: via `input.sender_revision`, `exists: false`, new
    error `UnknownRevision`;
  - after `session-of-another-principal`, in this order, each `RoleNotAllowed` (new):
    - `role-unnamed`: via `input.channel_id`, `all: [defined(posting_rule),
      defined(posting_rule.role), any: [not defined(input.sender_session), not
      defined(input.sender_revision), not defined(input.sender_role)]]`;
    - `role-not-allowed`: via `input.channel_id`, `all: [defined(posting_rule),
      defined(posting_rule.role), posting_rule.role != input.sender_role]`;
    - `session-runs-another-revision`: via `input.sender_session`, `agent_revision_id !=
      input.sender_revision`;
    - `revision-has-another-role`: via `input.sender_revision`, `role != input.sender_role`.

`ess specify validate` (0.99.25) answered `valid` with no warning for every form of this Outcome,
the two relations included, on a copy of the blocks at `ess/39` with the 19 presence tests
written as the table reads them: 180
block scenarios and the 14 of the whole system valid, and `scripts/check-layers.sh` passed
(`agentic.channel` reads layers 1 and 4 only). The view fields and the authored scenarios below
are not yet validated. The same copy at
`ess/38` refuses each `caller.` operand in a `when_related` predicate as
`unsupported_format_version` naming `ess/39`. Not run: synthesis, the interpreter, 0.99.26.

Breaking, for a caller of the channel block (each a `**Breaking:**` entry in `CHANGELOG.md`):

- A session party names its session (`sender_session`) to send or to post.
- An Operator channel opens only for its owner or its delegate, and takes messages only from them,
  the peer as the one the opener is not.
- A guard of the format raise whose answer moves for a row with the field absent, each named.
  `RequestDeployment` `promotion-changes-revision` (`blocks/9-composition/deployment.yaml:1029`)
  is one: a deployment's `revision_id` is `Optional` (an in-process draft has none), and a
  promotion from such a deployment is refused `PromotionChangesRevision` under the presence test.
  `ExpireDelegation`, `ExpireRecord` and `ExpireClaim` are not: an earlier outcome answers the
  absent case (`no-expiry` at `blocks/1-principals/delegation.yaml:474` and
  `blocks/3-capability/store.yaml:782-786`; for a claim `not-held`, as a held claim has
  `held_until` from its grant, `blocks/8-place/resource.yaml:513`).

## Scope

- `blocks/system.yaml`, `packs/system.yaml`: `format: ess/39`.
- The presence tests: `blocks/7-collaboration/channel.yaml`, `blocks/1-principals/delegation.yaml`,
  `blocks/3-capability/store.yaml`, `blocks/8-place/resource.yaml`, `blocks/4-agent/harness.yaml`,
  `blocks/7-collaboration/trigger.yaml`, `blocks/9-composition/deployment.yaml`,
  `packs/source-control/blocks/change.yaml`, `packs/tracking/blocks/queue.yaml`.
- `blocks/7-collaboration/channel.yaml`: the actor attribute, the fields, relations and view
  fields, the `PostingRule` member, the inputs, outcomes and errors above, the UNMAPPED notes at
  `:130-133`, `:188-191`, `:692-696` and `:1242-1244` rewritten to what stays unmapped.
- Authored scenarios under `blocks/scenarios/channel/` (three new), listed at the end of
  `blocks/ess-inputs.yaml`; a scenario under the block of each presence test that changes an
  answer, where none walks the absent case.
- `CHANGELOG.md`, `## [Unreleased]`: one Added line and the `**Breaking:**` entries.
- Generated, in the order and with the readers `story:message-origin-checks` lists under Scope
  (`task ports:generate`, `task ui:panels`, `task ui:derive`, `task generate`,
  `task operator:build`, `task projections:generate`, `task bundles:generate`,
  `task docs:generate`): `blocks/ports.json`, `ui/views/`, `ui/operator/built/` and
  `ui/operator/built.sources.sha256`, `crates/agenticstudio/src/generated/architecture/`,
  `architectures/projections/` (the `403` answers and `x-ess-caller`), `bundles/`, `docs/blocks/`,
  `docs/architectures/`, `docs/catalog/`, `docs/packs/` (`docs/packs/tracking/queue.md`,
  `docs/packs/source-control/change.md`; written by `task docs:generate`, held by
  `task check:docs`), `website/src/generated/`, `website/static/`. The
  channel protocol does not change (no new command).

## Not in this story

- The two identifier comparisons above (a party with its principal or session; the peer named at
  open with the delegate): no ESS release compares two identifier types.
- `story:delegated-session-control` (R136): refusing a `requested_by` of `EndSession` or
  `RecordRestart` that is neither the session's principal nor an active delegate
  (`harness.yaml:1440-1445`), and `story:approver-rule` (R139): refusing a grantor, revoker or
  delegator other than the caller (`delegation.yaml:16-20`). The blocker names them, but no actor
  that may invoke those commands has a credential attribute (`EndSession`, `RecordRestart` and
  `GrantDelegation` are named by no actor's `may`; `agentic.authority.Steward` declares none), so
  each needs an actor first. The guard form exists (`delegate != caller.principal` in a related
  row from `ess/39`, `when_subject` from `ess/16`). They are
  `story:caller-checks-for-session-control-and-grants` (draft), on
  `blocks/4-agent/harness.yaml`, `blocks/1-principals/delegation.yaml` and
  `blocks/6-governance/authority.yaml`.
- Replacing R140's `sender_principal` by `delegate != caller.principal`: the input stays, so no
  caller breaks.
- Which delegated action covers a send, a proof check of an answer, a pick joined to its question,
  a pick used once: not ESS limits (R140, R141).

## Acceptance

ESS checks a scenario's views once, after its whole timeline. A step item is that step's outcome,
error or event; a view item holds at the end of its scenario. Each `Participant` caller names
`party`, `party_kind` and `principal`, and `session` where its party is a session.

1. `blocks/system.yaml` and `packs/system.yaml` declare `ess/39`; `ess specify validate --path
   blocks --strict-requires` and `--path .` answer `valid` with no ESS-COMMAND-005.
2. Scenario `operator-channel-parties` (`blocks/scenarios/channel/operator-channel-parties.yaml`):
   principals O (Human), D (Agent), X (Agent); `GrantDelegation` d1 from O to D. `OpenChannel` kind
   `Operator`, owner O, delegation d1, peer D, by a caller whose principal is X: outcome
   `opener-not-owner-or-delegate`, refused `NotAnOperatorParty`.
3. Same scenario, the same open by O: `opened` (channel C); at the end the `Channels` row of C has
   `delegate` D and `opener_principal` O.
4. Same scenario, `SendMessage` on C from D to O by party D whose principal is X: outcome
   `not-an-operator-party`, refused `NotAnOperatorParty`.
5. Same scenario, the same by party D whose principal is O: outcome `operator-peer-is-the-opener`,
   refused `NotAnOperatorParty`.
6. Same scenario, the same by party D whose principal is D: `sent`; from O to D by O: `sent`.
7. Scenario `sender-session-checks` (`blocks/scenarios/channel/sender-session-checks.yaml`): steps
   1-7 of `blocks/scenarios/harness/restart-lineage.yaml` (principal P, sessions S and S');
   `OpenChannel` by principal party A, peer S (`Session`) (channel C). `SendMessage` on C from S to
   A by `{party: S, party_kind: Session, principal: P, session: S}`, no `sender_session`: outcome
   `session-unnamed`, refused `SessionUnnamed`.
8. Same scenario, the same with `sender_session` S': outcome `session-not-the-callers`, refused
   `NotTheSender`.
9. Same scenario, the same by a caller whose `session` and `sender_session` are a session nobody
   opened: outcome `unknown-session`, refused `UnknownSession`.
10. Same scenario, `sender_session` S by a caller whose principal is A: outcome
    `session-of-another-principal`, refused `NotTheSessionsPrincipal`.
11. Same scenario, `sender_session` S by the caller of item 7: `sent`.
12. Scenario `post-role-rule` (`blocks/scenarios/channel/post-role-rule.yaml`): the setup of item 7;
    `PublishRevision` R2 of the same agent, role `coordinator`; `OpenSession` S3 of P running R2;
    `OpenSharedChannel` T (`Topic`); S and S3 subscribe as `Session` parties; `SetPostingRule` on T
    with `role: coordinator`: `set`. `PostMessage` on T by S, with no `sender_revision`: outcome
    `role-unnamed`, refused `RoleNotAllowed`.
13. Same scenario, by S, `sender_session` S, `sender_revision` R (restart-lineage's, role `coder`),
    `sender_role: coder`: outcome `role-not-allowed`, refused `RoleNotAllowed`.
14. Same scenario, by S, `sender_session` S, `sender_revision` R2, `sender_role: coordinator`:
    outcome `session-runs-another-revision`, refused `RoleNotAllowed`.
15. Same scenario, by S, `sender_session` S, `sender_revision` R, `sender_role: coordinator`:
    outcome `revision-has-another-role`, refused `RoleNotAllowed`.
16. Same scenario, `sender_revision` naming a revision nobody published: outcome
    `unknown-revision`, refused `UnknownRevision`.
17. Same scenario, by S3, `sender_session` S3, `sender_revision` R2, `sender_role: coordinator`:
    `posted`.
18. Same scenario, by S3 with `sender_session` S: outcome `session-not-the-callers`, refused
    `NotTheSender`; by S3 with a caller principal A: outcome `session-of-another-principal`.
19. Same scenario, a second topic T2 with no rule, S subscribed: `PostMessage` by S with no
    `sender_session`: outcome `post-session-unnamed`, refused `SessionUnnamed`; with
    `sender_session` S: `posted`. At the end the `Posts` view holds the two posts of S3 and S.
20. The 36 authored sends and posts (all by principal parties) and the other channel scenarios
    pass unchanged.
21. Each presence test of the format raise: the scenario that walks its absent case, where the
    answer moved, names the outcome; every block scenario passes. `RequestDeployment`
    `promotion-changes-revision` (`deployment.yaml:1029`) is named: a promotion from a deployment
    with no `revision_id` is refused `PromotionChangesRevision`. `ExpireDelegation`, `ExpireRecord`
    and `ExpireClaim` keep their answers, the absent case answered by an earlier outcome
    (`delegation.yaml:474`, `store.yaml:782-786`, `resource.yaml:513`).
22. The UNMAPPED notes name what `ess/39` does not cover (two identifier types) and no longer
    name ESS-COMMAND-003 for a caller read in a related row.
23. `CHANGELOG.md`, `## [Unreleased]`: an Added line naming R140 and R141 and the `**Breaking:**`
    entries of the Outcome.
24. Every generator of the Scope ran and the gates pass: `task check:blocks`, `task check:fields`,
    `task check:ports`, `task check:ui`, `task check:generated`, `task check:operator`,
    `task check:projections`, `task check:bundles`, `task check:docs`. The synthesis time of
    `check:blocks` and `check:fields` on a cold cache is written here beside the times of
    `story:ess-pin-and-synthesis-time`.
25. The test step: no test over 60 s, the step within 120 s.
26. The block suite counts no fewer scenarios than `story:ess-pin-and-synthesis-time` reaches on
    0.99.26 (its Acceptance 4, the count written there), and every synthesized
    `MarkDelivered`, `MarkRead`, `MarkReadInTurn` and `MarkLost` scenario of that story is still
    synthesized and passes, none refused ESS-SYNTH-004. The new `session-unnamed` presence test
    sits just before `not-the-delegate`; `channel.yaml:1330-1334` records that such a presence
    test made synthesis arrange those scenarios so that they fail (R140).

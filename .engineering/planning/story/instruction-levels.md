---
format: aep.planning-md/3
id: story:instruction-levels
kind: story
status: implemented
title: Instruction items with a user-global scope, a rank and a revision rule
relations:
- decomposes: epic:building-blocks
- informed_by: story:block-remainders
- informed_by: story:governance-types
scope:
- confidence: cited
  path: blocks/3-capability/knowledge.yaml
- confidence: cited
  path: blocks/ess-inputs.yaml
- confidence: inferred
  path: blocks/ports.json
- confidence: cited
  path: blocks/scenarios/knowledge
- confidence: inferred
  path: docs/blocks/3-capability/knowledge.md
- confidence: inferred
  path: ui/views
revision: 11
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T23:00:40Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-30T10:26:23Z", actor: "human:operator", revision: 10}
- {from: "active", to: "implemented", at: "2026-11-30T14:19:42Z", actor: "human:operator", revision: 11, decided_on: {"recorded":{"test_result":1}}}
---
## Problem

R149 (adopter's R14, G12, G17, G36): an adopter modelling an operations setup, read against main
658f9d7. A session name is held by one open session at a time; a classifier decides in a session's
permission mode; instruction items have a user-global level above organization, a rank, and a rule
of who may revise them with whose approval, exempting a session's main thread but not its
sub-agents. Example: a second session taking the operator's name is refused; mode `auto` is
decided by a classifier; the user-global instruction file is revised only by the operator's main
thread after the owner approves that exact change.

What batch p already covers, not repeated here (`story:block-remainders` M27):

- One open session per name: `NameSession` refuses a name another open session has
  (`SessionNameInUse`), and the name of an ended session is free (`blocks/4-agent/harness.yaml:1160-1194`;
  scenario `blocks/scenarios/harness/session-name-in-use.yaml`).
- A classifier deciding in a mode: `PermissionMode.decider` names the one decider of every tool
  call of a session in the mode (`harness.yaml:85-115`; scenario
  `blocks/scenarios/harness/classifier-mode-decides.yaml`).

What remains, in `agentic.knowledge` (`blocks/3-capability/knowledge.yaml`):

- `KnowledgeScope` is `[Organization, Repository]` (`:24-30`).
- A `KnowledgeItem` has no rank (`:33-72`).
- `ReviseKnowledge` takes any revision of a published item from anyone (`:138-161`); it has no
  refusal but its state.

## Outcome

The knowledge block is layer 3. It reads neither a harness session (layer 4: its role, its
principal) nor an authority decision (layer 6), and `scripts/check-layers.sh` rule 1 refuses a
`HarnessSessionId` or `DecisionId` field here. So the revision rule reads what the caller states:
the principal who revises, whether its session is a sub-agent, and the digest the owner's
approval named. A `PrincipalId` (layer 1) is below the block.

- `KnowledgeScope` gains `UserGlobal`: an item for every agent the owner runs, in every
  organization and repository, above `Organization`. It names no target; `ScopeTargetMissing`
  stays the Repository rule.
- `KnowledgeItem` gains, each a field of the `Knowledge` view:
  - `rank: Integer` (invariant `rank >= 0`): among items of one scope and kind, a higher rank is
    read first and wins where two say different things;
  - `editor: Optional<agentic.shared.PrincipalId>` (relation `references`
    `agentic.principal.Principal`): the one principal who may revise it; absent, any author;
  - `main_thread_only: Boolean`: a sub-agent session may not revise it;
  - `needs_approval: Boolean`: a revision needs the owner's approval of that exact content.
- `PublishKnowledge` takes `rank: Optional<Integer>`, `editor`, `main_thread_only:
  Optional<Boolean>` and `needs_approval: Optional<Boolean>` as optional inputs and sets
  `rank: {input: rank, else: 0}`, `editor`, `main_thread_only: {input: main_thread_only, else:
  false}` and `needs_approval: {input: needs_approval, else: false}`. A rank below 0 is refused:
  outcome `negative-rank`, input-only `when:` over `all: [defined(rank), rank < 0]`, declared
  after `repository-missing`; new error `NegativeRank` (field `rank`).
- `ReviseKnowledge` takes three more inputs: `editor: agentic.shared.PrincipalId` (the principal
  of the revising session), `by_sub_agent: Boolean` (the revising session's role is
  `agentic.harness.SessionRole.SubAgent`, stated by the harness that calls) and
  `approved_digest: Optional<String>` (the content digest the owner's approval named; `digest` is
  a `String` of `agentic.shared.Content`). Outcomes in this declared order:
  - `no-such-item`: `unknown_instance`, new error `KnowledgeNotFound` (field `knowledge_id`);
  - `not-the-editor`: `when_subject` over `all: [defined(editor), editor != input.editor]`, new
    error `NotTheEditor` (field `knowledge_id`);
  - `sub-agent-not-main-thread`: `when_subject` over
    `all: [main_thread_only == true, input.by_sub_agent == true]`, new error
    `SubAgentMayNotRevise` (field `knowledge_id`);
  - `approval-not-of-this-change`: `when_subject` over `all: [needs_approval == true, any: [not
    defined(input.approved_digest), input.approved_digest != input.content.digest]]`, new error
    `ApprovalNotOfThisChange` (field `knowledge_id`);
  - `revised` and `wrong-state` as today.
- The approving command is `agentic.authority.ApproveDecision` on a decision whose subject is the
  change. Binding a decision to a subject digest is `story:governance-types` gap 5 (active). This
  story does not read that work: the caller passes the digest the approval named, and the block
  compares it with the content it revises. Edge `informed_by`.

`ess specify validate --strict-requires` (0.99.22) accepted these guards on a copy of the blocks,
and `scripts/check-layers.sh` passed on it.

## Scope

- `blocks/3-capability/knowledge.yaml`: the variant, fields, relation, inputs, outcomes, errors,
  view fields and the block summary (a user-global scope; the revision rule).
- Authored scenarios under `blocks/scenarios/knowledge` (new directory), listed in
  `blocks/ess-inputs.yaml`.
- Generated files through `task docs:generate` (`docs/blocks/3-capability/knowledge.md`,
  `blocks/ports.json`, `ui/views`).

## Shared surfaces

`story:artifact-references` (active) also has `blocks/3-capability/knowledge.yaml` in its scope: a
knowledge item's optional store, and `KnowledgeScope` `Repository` in its neutral form, a scope that
names a store or a workspace. Both stories change `KnowledgeScope`. This story is the adopter's
request (R149) and lands first; `story:artifact-references` rebases on it (edge
`story:artifact-references depends_on story:instruction-levels`, D-r3, taken on default).

`story:governance-types` gap 5 owns a
decision bound to a subject digest; this story neither changes `blocks/6-governance/authority.yaml`
nor reads its fields.

## Not in this story

- The knowledge block checking that `by_sub_agent` is the revising session's role, that `editor`
  is its principal, or that `approved_digest` is the digest of an approval that exists. Each is a
  row of a higher layer; the caller states it, as `ApproveDecision` states `tool_call_id`.
- An approval recorded in the knowledge block itself, and a decision bound to a digest
  (`story:governance-types` gap 5).
- A session's unique name and a classifier mode (covered above).
- How a runtime orders items of different scopes when it builds an agent's context; this story
  holds the level and the rank, not the reader.

## Acceptance

ESS checks a scenario's views once, after its whole timeline. A step item below is that step's
outcome, error or event; a view item holds at the end of its scenario. On 2026-12-01 from
09:00:00Z, domain `agentic.knowledge`. Item R is `PublishKnowledge`
`00000000-0000-4000-8000-0000000149a1`, kind `Instruction`, name `operator-rules`, scope
`UserGlobal`, content `{digest: sha256-rules-1, length: 900, class: instruction}`, rank 2, editor
`00000000-0000-4000-8000-0000000149e1`, main_thread_only true, needs_approval true. Content C2 is
`{digest: sha256-rules-2, length: 940, class: instruction}`.

1. Scenario `user-global-instruction` (1 publish R), step 1: outcome `published`.
2. At the end of `user-global-instruction`: the `Knowledge` row has `scope: UserGlobal`.
3. At the end of `user-global-instruction`: the `Knowledge` row has `rank: 2`.
4. At the end of `user-global-instruction`: the `Knowledge` row has
   `editor: 00000000-0000-4000-8000-0000000149e1`.
5. At the end of `user-global-instruction`: the `Knowledge` row has `main_thread_only: true`.
6. At the end of `user-global-instruction`: the `Knowledge` row has `needs_approval: true`.
7. Scenario `revise-rule` (1 publish R; then `ReviseKnowledge` of R with content C2: 2 by editor
   `00000000-0000-4000-8000-0000000149e2`, by_sub_agent false, approved_digest `sha256-rules-2`;
   3 by editor `...149e1`, by_sub_agent true, approved_digest `sha256-rules-2`; 4 by `...149e1`,
   by_sub_agent false, no approved_digest; 5 by `...149e1`, by_sub_agent false, approved_digest
   `sha256-rules-1`; 6 by `...149e1`, by_sub_agent false, approved_digest `sha256-rules-2`), step
   2: refused `NotTheEditor`.
8. Same scenario, step 3: refused `SubAgentMayNotRevise`.
9. Same scenario, step 4: refused `ApprovalNotOfThisChange`.
10. Same scenario, step 5, an approval of the earlier content: refused `ApprovalNotOfThisChange`.
11. Same scenario, step 6: outcome `revised`.
12. Same scenario, step 6: event `KnowledgeRevised` with
    `content: {digest: sha256-rules-2, length: 940, class: instruction}`.
13. At the end of `revise-rule`: the `Knowledge` row has `revision: 2`.
14. Scenario `revise-without-rule` (1 `PublishKnowledge` `00000000-0000-4000-8000-0000000149a2`,
    kind `Instruction`, name `team-notes`, scope `Organization`, content
    `{digest: sha256-notes-1, length: 300, class: instruction}`, no rank, editor or flags; 2
    `ReviseKnowledge` of it by `...149e2`, by_sub_agent true, no approved_digest, content
    `{digest: sha256-notes-2, length: 320, class: instruction}`), step 2: outcome `revised`.
15. At the end of `revise-without-rule`: the `Knowledge` row has `rank: 0`.
16. At the end of `revise-without-rule`: the `Knowledge` row has `main_thread_only: false`.
17. At the end of `revise-without-rule`: the `Knowledge` row has `needs_approval: false`.
18. At the end of `revise-without-rule`: the `Knowledge` view, which holds that one item,
    satisfies `not defined(editor)`.
19. Scenario `knowledge-refusals` (1 `PublishKnowledge` `00000000-0000-4000-8000-0000000149a3`,
    kind `Skill`, name `deploy`, scope `Organization`, content `{digest: sha256-deploy-1,
    length: 500, class: skill}`, rank -1; 2 `ReviseKnowledge` of
    `00000000-0000-4000-8000-0000000149ff`, never published, by `...149e1`, by_sub_agent false,
    content C2), step 1: refused `NegativeRank`.
20. Same scenario, step 2: refused `KnowledgeNotFound`.
21. `task check:blocks` passes (it runs `ess specify validate --path blocks --strict-requires` and
    `task check:layers`).
22. The test step: no test over 60 s, the step within 120 s.

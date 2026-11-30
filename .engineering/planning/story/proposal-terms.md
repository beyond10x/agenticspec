---
format: aep.planning-md/3
id: story:proposal-terms
kind: story
status: implemented
title: A change request's review reference, draft, review request, dependencies and armed merge, in the source-control pack
relations:
- decomposes: epic:building-blocks
- informed_by: story:governance-types
- informed_by: story:coding-field-blocks
scope:
- confidence: inferred
  path: docs/packs/source-control/change.md
- confidence: cited
  path: ess-inputs.yaml
- confidence: cited
  path: packs/source-control/blocks/change.yaml
- confidence: cited
  path: packs/source-control/kpis.yaml
- confidence: cited
  path: packs/source-control/pack.yaml
- confidence: cited
  path: packs/source-control/scenarios
revision: 12
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T23:00:39Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-30T07:04:08Z", actor: "human:operator", revision: 11}
- {from: "active", to: "implemented", at: "2026-11-30T09:24:29Z", actor: "human:operator", revision: 12, decided_on: {"recorded":{"test_result":1}}}
---
## Problem

R147 (adopter's R12, G4, G29): an adopter modelling an operations setup, read against main
658f9d7. A hand-back is checkable only when the change request a forge holds for it carries the
forge's terms. Example: an agent hands back branch B as change request `!42`, a draft that depends
on another change request; it is marked ready and a review is requested; a merge is armed to
happen when the pipeline succeeds; it merges at the newest head, with a green pipeline and an
approval of that head, under a grant.

The source-control pack's change request (`packs/source-control/blocks/change.yaml`) already holds
most of it: the branch (`source_reference`, `:48-49`), the head moved by `PushHead` (`:387-422`),
the pipeline verdict (`checks`, `ChecksVerdict` `Pending, Passed, Failed`, `:20-26`), the approval
bound to a head (`ApproveHead`, `:528-593`) and the merge refusals at a stale head, without an
approval of that head, with checks not passed and without an active grant (`MergeChangeRequest`,
`:595-688`). Missing: the forge's own reference, the draft and review-requested flags, the
change requests it depends on, a merge armed to happen when the checks pass, and a running
pipeline.

The terms go to the pack, not the core. A core block may not depend on a pack
(`scripts/check-layers.sh` rule 2), and the pack already links to the core: `ChangeRequest.proposal_id`
names the workspace proposal it carries (`change.yaml:68-70`), shown in the `ChangeRequests` view.
The core `agentic.workspace.Proposal` stays as it is. A removed workspace, with the archive it can
be recovered from, is `story:workspace-removed`.

## Outcome

In `agentic.scm.change` (`packs/source-control/blocks/change.yaml`):

- `ChangeRequest` gains, each a field of the `ChangeRequests` view:
  - `review_ref: Optional<String>`: the forge's own reference of the change request, such as `!42`;
  - `draft: Boolean`;
  - `review_requested: Boolean`;
  - `depends_on: Optional<List<agentic.scm.change.ChangeRequestId>>`: the change requests that
    must merge first;
  - `armed: Boolean` and `armed_by: Optional<agentic.shared.PrincipalId>`.
- `OpenChangeRequest` takes `review_ref`, `draft: Optional<Boolean>` and `depends_on` as optional
  inputs; `opened` sets `draft: {input: draft, else: false}`, `review_requested: false`,
  `armed: false` and `armed_by: {cleared: true}`.
- New commands, each refused on a change request that is not Open (`not-open`,
  `ChangeRequestNotOpen`, as `PushHead`):
  - `SetDraft` (actor `Contributor`; `change_request_id`, `draft: Boolean`, `at`): outcome
    `draft-set`, sets `draft`, emits `DraftSet` (`change_request_id`, `draft`, `at`);
  - `RequestReview` (actor `Contributor`; `change_request_id`, `at`): outcome `review-requested`,
    sets `review_requested: true`, emits `ReviewRequested` (`change_request_id`, `at`);
  - `ArmMerge` (actor `Merger`; `change_request_id`, `armed_by`, `at`): after `not-open`, refused on a draft
    (`draft`, `when_subject` `draft == true`, new error `ChangeRequestIsDraft`); outcome `armed`
    sets `armed: true` and `armed_by`, emits `MergeArmed` (`change_request_id`, `armed_by`, `at`);
  - `DisarmMerge` (actor `Merger`; `change_request_id`, `at`): outcome `disarmed` sets
    `armed: false` and clears `armed_by`, emits `MergeDisarmed` (`change_request_id`, `at`).
- What arming changes: `RecordChecks` gains outcome `merge-due`, declared after `stale-head` and
  before `recorded`, `when_subject` over `all: [armed == true, input.verdict == Passed]` (a guarded
  success outcome, as `authority.yaml`'s `exhausted`). It sets `checks` and emits
  `ChecksRecorded` and `MergeDue` (`change_request_id`, `head`, `armed_by`, `at`): the signal that
  an armed merge may now be made. An unarmed change request records the same verdict with
  `recorded` and no `MergeDue`. `PushHead` leaves `armed` as it is.
- `ChecksVerdict` gains `Running` (a pipeline started, not completed); `Pending` means none has
  started. `MergeChangeRequest` still refuses anything but `Passed`.
- `MergeChangeRequest` gains outcome `draft` (`when_subject` `draft == true`, error
  `ChangeRequestIsDraft`), declared after `stale-head` and before `not-approved`.
- A merge still needs both an approval of the head it merges (a reviewer's) and an active grant
  (`merged_under`, the merger's authority); this story changes neither refusal. The approval of a
  head for the core `MergeProposal` is `story:governance-types` gap 5, which this story neither
  repeats nor reads.

## Scope

- `packs/source-control/blocks/change.yaml`: the fields, inputs, commands, outcomes, error, events,
  enum variant and view fields above; the actors' `may` lists.
- Authored scenarios under `packs/source-control/scenarios`, listed in
  `packs/source-control/pack.yaml` and in the root `ess-inputs.yaml`, the only list
  `task check:fields` reads.
- `packs/source-control/kpis.yaml`: a KPI for `ChangeRequestIsDraft` where `scripts/check-kpis.sh`
  requires it.
- Generated pages through `task docs:generate` (`docs/packs/source-control/change.md`).

## Shared surfaces

- No core block changes. `story:standing-grants` lets a grant exclude `draft` and
  `review-requested` change requests; the authority evaluator reads these two fields, and the core
  authority block reads no pack, so there is no edge.
- `story:governance-types` (gap 5) changes the core `MergeProposal` in
  `blocks/8-place/workspace.yaml`; this story does not touch that file.

## Not in this story

- Refusing a merge while a change request in `depends_on` is not merged
  (`ess-blocker:one-related-row`): `MergeChangeRequest` already reads its one related row, the
  grant (`change.yaml:652-663`), and ESS refuses a second (ESS-COMMAND-004). `depends_on` is
  recorded and shown; a checker reads it.
- Withdrawing a review request, and a review clearing `review_requested`.
- The core `Proposal` gaining a branch, a review reference or a link to the pack.
- A removed workspace and its archive (`story:workspace-removed`).

## Acceptance

ESS checks a scenario's views once, after its whole timeline. A step item below is that step's
outcome, error or event; a view item holds at the end of its scenario. Steps 1-5 of each scenario
are steps 1-5 of `packs/source-control/scenarios/merge-needs-approval-of-head.yaml` (principals
`00000000-0000-4000-8000-000000000c01` owner, `00000000-0000-4000-8000-000000000c02` merger,
`00000000-0000-4000-8000-000000000c03` reviewer; a forge; repository
`00000000-0000-4000-8000-000000000c20`), on 2026-12-01 from 09:00:00Z. Every change request is
opened by `...0c02` with source_reference `agent/fix-42`, target_reference `main`, head `rev-1`.

1. Scenario `change-request-terms` (6 `OpenChangeRequest` `00000000-0000-4000-8000-000000000c50`
   with review_ref `!42`, draft true, depends_on `[00000000-0000-4000-8000-000000000c30]`; 7
   `ArmMerge` armed_by `...0c02`; 8 `MergeChangeRequest` head `rev-1`, merged_revision `rev-m1`,
   merged_by `...0c02`, merged_under `00000000-0000-4000-8000-000000000c99`; 9 `SetDraft` draft
   false; 10 `RequestReview`; 11 `RecordChecks` head `rev-1` verdict `Running`), step 7: refused
   `ChangeRequestIsDraft`.
2. Same scenario, step 8: refused `ChangeRequestIsDraft`.
3. Same scenario, step 9: event `DraftSet` with `draft: false`.
4. Same scenario, step 10: event `ReviewRequested`.
5. Same scenario, step 11: outcome `recorded`.
6. At the end of `change-request-terms`: the `ChangeRequests` row has `source_reference: agent/fix-42`.
7. At the end of `change-request-terms`: the row has `review_ref: "!42"`.
8. At the end of `change-request-terms`: the row has `draft: false`.
9. At the end of `change-request-terms`: the row has `review_requested: true`.
10. At the end of `change-request-terms`: the row has
    `depends_on: [00000000-0000-4000-8000-000000000c30]`.
11. At the end of `change-request-terms`: the row has `checks: Running`.
12. Scenario `armed-merge-is-due` (6 `OpenChangeRequest` `00000000-0000-4000-8000-000000000c60`
    without draft; 7 `SubmitReview` `00000000-0000-4000-8000-000000000c61` by `...0c03` of `rev-1`,
    verdict `Approve`; 8 `ApproveHead` `rev-1` on that review; 9 `GrantAuthority` to `...0c02` as in
    that file, with expires_at 2026-12-02T09:00:00Z (grant G); 10 `ArmMerge` armed_by `...0c02`;
    11 `RecordChecks` `rev-1` verdict `Running`; 12 `RecordChecks` `rev-1` verdict `Passed`; 13
    `MergeChangeRequest` head `rev-1`, merged_revision `rev-m1`, merged_by `...0c02`, merged_under
    G), step 10: outcome `armed`.
13. Same scenario, step 10: event `MergeArmed` with `armed_by: 00000000-0000-4000-8000-000000000c02`.
14. Same scenario, step 11: outcome `recorded`.
15. Same scenario, step 11: no `MergeDue` event.
16. Same scenario, step 12: outcome `merge-due`.
17. Same scenario, step 12: event `MergeDue` with `head: rev-1`.
18. Same scenario, step 13: outcome `merged`.
19. At the end of `armed-merge-is-due`: the `ChangeRequests` row has `armed: true`.
20. Scenario `disarmed-merge-not-due` (6 `OpenChangeRequest`
    `00000000-0000-4000-8000-000000000c70`; 7 `ArmMerge` armed_by `...0c02`; 8 `DisarmMerge`; 9
    `RecordChecks` `rev-1` verdict `Passed`), step 8: event `MergeDisarmed`.
21. Same scenario, step 9: outcome `recorded`.
22. Same scenario, step 9: no `MergeDue` event.
23. At the end of `disarmed-merge-not-due`: the `ChangeRequests` row has `armed: false`.
24. At the end of `disarmed-merge-not-due`: the `ChangeRequests` view, which holds that one change
    request, satisfies `not defined(armed_by)`.
25. Scenario `push-keeps-armed` (6 `OpenChangeRequest` `00000000-0000-4000-8000-000000000c80`; 7
    `ArmMerge` armed_by `...0c02`; 8 `PushHead` head `rev-2`), step 8: outcome `pushed`.
26. At the end of `push-keeps-armed`: the `ChangeRequests` row has `armed: true`.
27. At the end of `push-keeps-armed`: the `ChangeRequests` row has `head: rev-2`.
28. Scenario `commands-on-closed` (6 `OpenChangeRequest` `00000000-0000-4000-8000-000000000c90`
    with draft true; 7 `CloseChangeRequest`; 8 `SetDraft` draft false; 9 `RequestReview`; 10
    `ArmMerge` armed_by `...0c02`; 11 `DisarmMerge`), step 8: refused `ChangeRequestNotOpen`.
29. Same scenario, step 9: refused `ChangeRequestNotOpen`.
30. Same scenario, step 10, on a closed draft: refused `ChangeRequestNotOpen`, not
    `ChangeRequestIsDraft`; `not-open` is declared before `draft`.
31. Same scenario, step 11: refused `ChangeRequestNotOpen`.
32. The root `ess-inputs.yaml` lists the five new scenarios (`change-request-terms`,
    `armed-merge-is-due`, `disarmed-merge-not-due`, `push-keeps-armed`, `commands-on-closed`) beside
    `packs/source-control/scenarios/merge-needs-approval-of-head.yaml`, and `task check:fields`
    runs each of them.
33. `task check:fields` passes (it validates the core with the packs and runs the packs' authored
    scenarios), with `merge-needs-approval-of-head` and the pack's other scenarios unchanged.
34. `task check:blocks` passes.
35. The test step: no test over 60 s, the step within 120 s.

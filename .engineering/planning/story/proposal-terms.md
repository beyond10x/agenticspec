---
format: aep.planning-md/3
id: story:proposal-terms
kind: story
status: proposed
title: A proposal's branch, review reference, armed merge and merge preconditions; a removed workspace
relations:
- decomposes: epic:building-blocks
- informed_by: story:governance-types
- informed_by: story:coding-field-blocks
scope:
- confidence: cited
  path: blocks/8-place/workspace.yaml
- confidence: cited
  path: blocks/scenarios/workspace
revision: 3
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T23:00:39Z", actor: "human:operator", revision: 2}
---
## Problem

R147 (adopter's R12, G4, G29): an adopter modelling an operations setup, read against main
658f9d7. The core workspace block's proposal should carry what the source-control pack holds, or
link to it, so a hand-back is checkable without mirroring the pack. Example: an agent hands back
branch B with change request CR; a merge is armed to happen when the pipeline succeeds; it merges
only at the newest head, with a green pipeline and an approval of that head, under a grant.

- `MergeProposal` checks only state (`blocks/8-place/workspace.yaml:551-580`; `merged_under`
  optional, `:558`).
- A workspace has no terminal state (`workspace.yaml:47-52`).

`story:governance-types` gap 5 makes `MergeProposal` need an approval of the head it merges; this
story adds the rest of the proposal's terms.

## Outcome

Either `Proposal.change_id` referencing the pack's change, with `MergeProposal` delegating to its
guards, or in the core (the story settles which before it leaves proposed):

- `Proposal.branch`, `review_ref`, `draft`, `review_requested`, `depends_on`;
- `ProposalHead` moved by a `PushHead` command;
- `ArmMerge` and `DisarmMerge`;
- `MergeProposal` refuses a revision other than the newest head, a pipeline not succeeded, no
  approval of that head, no grant;
- `Workspace` gains a terminal `Removed`, with the archive it was recovered by.

## Acceptance

- Scenario `merge-at-stale-head`: head H2 pushed after approval of H1; merge at H2: refused.
- Scenario `armed-then-merged`: armed, pipeline succeeds, merge: `merged` with `merged_under` set.
- `ess specify validate --path blocks --strict-requires` and `task check:blocks` pass.

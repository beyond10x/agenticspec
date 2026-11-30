---
format: aep.planning-md/3
id: story:workspace-removed
kind: story
status: implemented
title: A removed workspace, with the archive it can be recovered from
relations:
- decomposes: epic:building-blocks
- informed_by: story:proposal-terms
scope:
- confidence: cited
  path: blocks/8-place/workspace.yaml
- confidence: cited
  path: blocks/ess-inputs.yaml
- confidence: inferred
  path: blocks/ports.json
- confidence: cited
  path: blocks/scenarios/workspace
- confidence: inferred
  path: docs/blocks/8-place/workspace.md
- confidence: cited
  path: kpis/catalogue.yaml
- confidence: inferred
  path: ui/views
revision: 8
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T07:04:08Z", actor: "human:operator", revision: 6}
- {from: "proposed", to: "active", at: "2026-11-30T07:04:09Z", actor: "human:operator", revision: 7}
- {from: "active", to: "implemented", at: "2026-11-30T09:24:29Z", actor: "human:operator", revision: 8, decided_on: {"recorded":{"test_result":1}}}
---
## Problem

R147 (adopter's R12): an adopter modelling an operations setup, read against main 658f9d7. A
workspace that is removed (a checkout deleted, a worktree pruned) must end, and name the archive
it can be recovered from. Split out of `story:proposal-terms`, which keeps the change request's
terms in the source-control pack; this part is the core workspace block's.

- A workspace has no terminal state: `Ready` and `Held` only (`blocks/8-place/workspace.yaml:49-59`),
  and removing one is UNMAPPED (`workspace.yaml:47-48`).
- `GrantLease` relies on nothing deleting a workspace (`workspace.yaml:325-329`); a lease on a
  removed workspace would still be requested and granted (`RequestLease` `:287-318`, `GrantLease`
  `:320-370`).

## Outcome

- `Workspace` gains the terminal state `Removed` and the transition `remove` from
  `[Ready, Held]`. A `Held` workspace always has a live lease, so `leases-live` refuses it; the
  transition names `Held` so that `leases-live`, not `wrong-state`, answers on a held workspace.
  Only a `Removed` workspace reaches `wrong-state`.
- `Workspace.archive: Optional<agentic.shared.RecordId>` (relation `references`
  `agentic.store.Record`, as `Proposal.handback`): the record of an artifact store that holds the
  archive the workspace can be recovered from. The `Workspaces` view gains `archive`.
- New command `RemoveWorkspace` (actor `Keeper`; input `workspace_id`,
  `archive: Optional<agentic.shared.RecordId>`, `at`), outcomes in this declared order:
  - `unknown`: `unknown_instance`, error `UnknownWorkspace`;
  - `leases-live`: a row-set guard over `Lease` with
    `all: [workspace_id == input.workspace_id, state == Live]`, `exists: true`, new error
    `LeasesLive` (field `workspace_id`); it covers a shared workspace, which stays `Ready` under
    live leases;
  - `removed`: moves by `remove`, sets `archive`, emits `WorkspaceRemoved` (`workspace_id`,
    `archive`, `at`);
  - `wrong-state`: new error `WorkspaceStateConflict` (field `state`).
- `RequestLease` gains `workspace-removed` after `unknown-workspace`
  (`when_related: {via: input.workspace_id, predicate: state == Removed}`), and `GrantLease` gains
  `workspace-removed` before `exclusive-held` (`when_related: {via: workspace_id, predicate:
  state == Removed}`); both answer the new error `WorkspaceIsRemoved` (field `workspace_id`).
- The UNMAPPED note at `workspace.yaml:47-48` and the comment above `GrantLease` (`:325-329`) say
  that a removed workspace keeps its row and takes no lease.

## Scope

- `blocks/8-place/workspace.yaml`: the state, transition, field, relation, command, outcomes,
  errors, event, view field, actor's `may` and comments above.
- Authored scenarios under `blocks/scenarios/workspace`, listed in `blocks/ess-inputs.yaml`.
- `kpis/catalogue.yaml`: a KPI per new refusal where `scripts/check-kpis.sh` requires it.
- Generated files through `task docs:generate` (`docs/blocks/8-place/workspace.md`,
  `blocks/ports.json`, `ui/views`).

## Shared surfaces

`blocks/8-place/workspace.yaml` is in the scope of the active `story:governance-types` (gap 5,
`MergeProposal`). Neither reads the other's work, so there is no edge; whichever lands second
rebases.

## Not in this story

- A check that the archive record exists: `RemoveWorkspace`'s related read is the lease row set.
- Ending the requested leases of a removed workspace; they stay `Requested` and are never granted.
- Recovering a workspace from its archive.
- The simulator modelling a removed workspace.

## Acceptance

ESS checks a scenario's views once, after its whole timeline. A step item below is that step's
outcome, error or event; a view item holds at the end of its scenario. Workers are parties
`00000000-0000-4000-8000-0000000000b1` (b1) and `00000000-0000-4000-8000-0000000000b2` (b2).

1. Scenario `remove-workspace` (on 2026-12-01 from 09:00:00Z: 1 `CreateWorkspace` by b1, kind
   `Worktree`, sharing `Exclusive`, base_revision `rev-1` (W); 2 `RequestLease` on W by b1, expires
   10:00:00Z (L1); 3 `GrantLease` L1; 4 `RequestLease` on W by b2 (L2); 5 `RemoveWorkspace` W with
   archive `00000000-0000-4000-8000-0000000000d1`; 6 `ReleaseLease` L1 by b1; 7 the same
   `RemoveWorkspace`; 8 `GrantLease` L2; 9 `RequestLease` on W by b2; 10 `RemoveWorkspace` W),
   step 5: refused `LeasesLive`.
2. Same scenario, step 5: no `WorkspaceRemoved` event.
3. Same scenario, step 7: outcome `removed`.
4. Same scenario, step 7: event `WorkspaceRemoved` with
   `archive: 00000000-0000-4000-8000-0000000000d1`.
5. Same scenario, step 8: refused `WorkspaceIsRemoved`.
6. Same scenario, step 9: refused `WorkspaceIsRemoved`.
7. Same scenario, step 10: refused `WorkspaceStateConflict`.
8. At the end of `remove-workspace`: the `Workspaces` row of W has `state: Removed`.
9. At the end of `remove-workspace`: the `Workspaces` row of W has
   `archive: 00000000-0000-4000-8000-0000000000d1`.
10. At the end of `remove-workspace`: the `Leases` row of L2 has `state: Requested`.
11. Scenario `remove-shared-workspace` (1 `CreateWorkspace` by b1, kind `Checkout`, sharing
    `SharedReadWrite`, base_revision `rev-1`; 2 `RequestLease` by b1; 3 `GrantLease`, outcome
    `granted-shared`; 4 `RemoveWorkspace`), step 4: refused `LeasesLive`.
12. At the end of `remove-shared-workspace`: the `Workspaces` row has `state: Ready`; the shared
    workspace was never `Held`, so only `leases-live` refused its removal.
13. `task check:blocks` passes (it runs `ess specify validate --path blocks --strict-requires`),
    with the existing workspace scenarios unchanged.
14. The test step: no test over 60 s, the step within 120 s.

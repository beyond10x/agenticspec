---
format: aep.planning-md/3
id: story:cloudspec-accepts-model
kind: story
status: implemented
title: A model unit is admitted against cloudspec's accepted list
scope:
- confidence: inferred
  path: AGENTS.md
- confidence: inferred
  path: CHANGELOG.md
- confidence: inferred
  path: bundles/cloudspec-accepts.yaml
- confidence: inferred
  path: crates/agenticspec-sim/tests/cases/deploy_kinds.rs
- confidence: inferred
  path: docs/deployment.md
revision: 9
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T18:46:38Z", actor: "human:operator", revision: 7}
- {from: "proposed", to: "active", at: "2026-11-30T18:46:38Z", actor: "human:operator", revision: 8}
- {from: "active", to: "implemented", at: "2026-11-30T18:54:20Z", actor: "human:operator", revision: 9, decided_on: {"recorded":{"test_result":1}}}
---
# A model unit is admitted against cloudspec's accepted list

cloudspec's translator now takes the unit kind `model` (to a stateless service) and the role
`model-server` (the image the deployment binding binds to the role; none bound is refused there
as `role_runtime_unbound`). Its commit: e5c5c62dc9533451b0500b69af6323748b282ce4.

## Change

- `bundles/cloudspec-accepts.yaml`: `cloudspec_commit` the commit above; `unit_kinds` gains
  `model`; `roles` gains `model-server`.
- `agenticspec deploy bundle` and `deploy check` admit a packing unit of kind `model` against
  the committed copy; a `store` unit stays refused.
- The test that refused a `store` or `model` unit refuses only the `store` unit, and a new case
  admits a `model` unit whose bundle writes `code: {role: model-server}`.
- `docs/deployment.md` (the accepted list paragraph) and `AGENTS.md` (the `bundles/` row) name
  the new kind and role; CHANGELOG under [Unreleased].

## Acceptance

1. `agenticspec deploy check` of a packing with a `model` unit against the committed copy names
   no `unit_not_hosted` for that unit (test in `crates/agenticspec-sim/tests/cases/deploy_kinds.rs`).
2. A `store` unit is still refused with `unit_not_hosted: unit <name>: kind store is not in the
   accepted list` (same file).
3. `task check:bundles` and `task test` pass; committed bundles are byte-identical or regenerated
   in the same change.
4. `docs/deployment.md` states `model` among the unit kinds and `model-server` among the roles,
   with the cloudspec commit above.

## Not in this story

- A probe for a model unit: cloudspec reads the role's checks from the deployment binding's
  `roles.model-server.checks`; agenticspec's runtime entries carry none, so cloudspec records the
  loss.

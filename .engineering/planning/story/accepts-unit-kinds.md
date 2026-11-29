---
format: aep.planning-md/3
id: story:accepts-unit-kinds
kind: story
status: implemented
title: A component's accepts names unit kinds, roles and shapes
relations:
- decomposes: epic:architecture-deployment
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T05:11:58Z", actor: "human:operator", revision: 2, decided_on: {"recorded":{"test_result":1}}}
- {from: "proposed", to: "active", at: "2026-11-29T05:11:58Z", actor: "human:operator", revision: 3, decided_on: {"recorded":{"test_result":1}}}
- {from: "active", to: "implemented", at: "2026-11-29T05:11:58Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

`bundles/cloudspec-accepts.yaml` states the unit kinds and roles cloudspec af104709 accepts, as
cloudspec confirmed (its `translation/accepts.yaml`): unit kinds `core` (as service), `service`,
`agent`; `job` and `scheduled` are refused as unit kinds (an agent unit takes the shape `job` or
`scheduled` instead; shapes `service`, `job`, `scheduled`, the last with a five-field cron
`schedule`); `store` and `model` are not accepted. Roles: `agent-runtime`, `model-route:<name>`,
`operator-ui`, `control-plane-ui`, `ui`; `core-runtime`, `start-jobs` and `model-server` are not
accepted. Admission against the copy then refuses, before translation, what cloudspec refuses.

## Scope

- `bundles/cloudspec-accepts.yaml` (`unit_kinds`, `roles`; add `shapes` only if admission needs it).
- `crates/agenticspec-sim/src/deploy/admit.rs` (how a unit kind and a role are admitted against the
  copy; `unit_not_hosted`, `role_unknown` or the existing names).
- Find where agenticspec writes units of kind `job`, `scheduled`, `store`, `model` and the roles
  `core-runtime`, `start-jobs`, `model-server` (`deploy/packing.rs`, `deploy/bundle.rs`,
  `bindings/`): say which fixture bundles carry them and what admission against the new copy does
  to each. If a fixture binding targets cloudspec and would now be refused, the bundle tests must
  say so explicitly (a fixture admitted against another accepts list, or the refusal expected);
  never weaken the copy to keep a fixture green.
- Tests in `crates/agenticspec-sim/tests/cases/`; `bundles/*` regenerated; docs/deployment.md,
  AGENTS.md row, CHANGELOG.md (Breaking where admission refuses more).

## Acceptance

- Failing first: a binding whose packing gives a `job` (or `scheduled`, `store`, `model`) unit, or
  a role `start-jobs`, is refused against the copy, naming the unit and the kind or role; an
  agent unit with shape `scheduled` and a cron schedule is admitted.
- `task check` green; every fixture bundle's admission result named in the report.

## Not in scope

cloudspec's coming `cloudspec-architecture/2` (bundles are unaffected; cloudspec reads
`agenticspec-deployment/1`).

## Delivered

In batch 10 (integration/2026-11-29-d, PR #53, merge 7e9c076). 

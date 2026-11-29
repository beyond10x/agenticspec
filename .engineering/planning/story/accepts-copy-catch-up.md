---
format: aep.planning-md/3
id: story:accepts-copy-catch-up
kind: story
status: implemented
title: The cloudspec accepts copy states the Interface slice
relations:
- decomposes: epic:architecture-deployment
- informed_by: story:ingress-unit-ports
- informed_by: story:ui-upstream-secret
revision: 5
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T00:44:22Z", actor: "human:operator", revision: 2, decided_on: {"recorded":{"test_result":1}}}
- {from: "proposed", to: "active", at: "2026-11-29T00:44:22Z", actor: "human:operator", revision: 3, decided_on: {"recorded":{"test_result":1}}}
- {from: "active", to: "implemented", at: "2026-11-29T00:44:22Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

`bundles/cloudspec-accepts.yaml`, agenticspec's copy of what the cloudspec translator accepts,
matches cloudspec main af104709c228e89942a128b370e536a391ff5a5b (`translation/accepts.yaml`, read
from the cloudspec repository at that commit; read only, never
edit that repository), and `cloudspec_commit` names that commit. Admission against the cloudspec
target (`deploy bundle` / `deploy check` with the accepted list) then says what that translator
does with what batch 8 added, before a bundle is handed to it:

- Interface ports on a unit: accepted (cloudspec maps each to the served port of the ingress entry
  that gives it).
- an `env` value `{served_names: host_port}`: accepted (the carried text becomes the workload's
  environment value).
- `ui.<ui>.upstream.secret`: cloudspec refuses it (`upstream_secret_unsupported`; it has no
  construct that presents an upstream credential). Admission names this as a requirement the target
  does not meet, in the same form as the existing refusals of things the copy does not accept,
  naming the UI.

## Scope

- `bundles/cloudspec-accepts.yaml` (format `agenticspec-cloudspec-accepts/1`, today
  `cloudspec_commit: null`): extend the format only as far as needed to state the three facts above
  (for example `interface_ports: true`, `env_forms: [served_names]`, `ui_upstream_keys: [unit, port,
  path]`); keep the version unless a reader would misread the new file.
- `crates/agenticspec-sim/src/deploy/admit.rs` (`Accepts`, `ACCEPTS_FORMAT`, the admission
  refusals), `cli.rs` where the copy is read.
- Tests in `crates/agenticspec-sim/tests/cases/` (admit or deploy_ui).
- `bundles/sources.sha256` (regenerated), docs/deployment.md (the accepts copy), AGENTS.md row,
  CHANGELOG.md.

## Acceptance

- Failing first: a binding with `ui.operator.upstream.secret` admitted against the copy is refused
  (or reported unmet, as the existing form is) naming the UI and `upstream.secret`; a binding
  without it is admitted as before; a bundle with Interface ports and served names is admitted.
- The copy's `cloudspec_commit` is af104709c228e89942a128b370e536a391ff5a5b.
- `task check` green.

## Not in scope

Reading cloudspec's file at build or test time (the copy stays a committed file); changing
cloudspec.

## Delivered

In batch 9 (integration/2026-11-29-c, PR #51, merge 0e5f242).

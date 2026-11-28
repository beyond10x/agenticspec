---
format: aep.planning-md/3
id: story:ui-upstream-secret
kind: story
status: implemented
title: A binding names the credential a UI presents to its upstream (R128)
relations:
- decomposes: epic:architecture-deployment
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T22:23:47Z", actor: "human:operator", revision: 2, decided_on: {"recorded":{"test_result":1}}}
- {from: "proposed", to: "active", at: "2026-11-28T22:23:47Z", actor: "human:operator", revision: 3, decided_on: {"recorded":{"test_result":1}}}
- {from: "active", to: "implemented", at: "2026-11-28T22:23:47Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

A binding states the credential a client of the runtime UI interface presents to the unit that
serves it, by secret name and never a value (R128). `ui.<ui>.upstream.secret: <name>` names it.
The bundle carries it on both sides: the UI unit's `upstream` gains `secret: <name>` and its
`secrets` the name; the upstream unit already holds the name, because a part of it declares the
secret (`parts.<p>.secrets`), which admission requires. The client presents it as the interface's
`bearer` credential (`ui/runtime.openapi.yaml:175-184`), and every Interface port names the
refusal of a missing one (`Unauthenticated`, `story:interface-ports`). A client unit and its
upstream unit then share one declared secret. Design: owner decision D4 of batch 8.

## Scope

- `crates/agenticspec-sim/src/deploy/ui.rs` (cited): `UPSTREAM_KEYS` `:109` gains `secret`;
  `upstream_problems` `:306` checks its form; `upstream` `:405` copies it; the unit built near
  `:609-628` carries it in `secrets`; `check` near `:645` reads it back.
- `crates/agenticspec-sim/src/deploy/grants.rs` (cited): the name through `is_name`
  (`secret_value`) and through the upstream unit's declared secrets (`secret_undeclared`), at
  bundle and at check.
- `crates/agenticspec-sim/tests/cases/deploy_ui.rs` (cited in `AGENTS.md`).
- `docs/deployment.md` (the `ui:` key), `design/deployment.md` K17, `CHANGELOG.md`, `AGENTS.md`
  (the `deploy/ui.rs` row).

## Acceptance

- Given a binding with `ui.operator.upstream.secret: ui-client-token` and a part of the core unit
  that declares `ui-client-token`, when `deploy bundle` runs, the `operator-ui` unit has
  `upstream.secret: ui-client-token` and `secrets: [ui-client-token]`, and `deploy check` admits the
  bundle. Failing first: that test.
- Given the same binding and no part of the upstream unit declaring the secret, `deploy bundle`
  refuses `secret_undeclared` naming the UI and the upstream unit.
- Given a value that is no secret name (a long token-like run), `deploy bundle` refuses
  `secret_value` without echoing it.
- Given a written bundle whose UI unit's `upstream.secret` is missing from its `secrets`, or names
  a secret its upstream unit does not hold, `deploy check` refuses `secret_undeclared`.
- Given a binding without `upstream.secret`, the bundle is the same bytes as before (the fixture
  bundles and `bundles/sources.sha256` do not change).
- Given the test step, no test runs over 60 s and the step ends within 120 s.

## Not in scope

An authenticator per export with its scheme and issuer (`story:ingress-admission`, design/ingress.md
I6); the session cookie of a browser; how a target mounts the secret into the static server.

## Delivered

In batch 8 (integration/2026-11-28-f, PR #49, merge 033f7f9).

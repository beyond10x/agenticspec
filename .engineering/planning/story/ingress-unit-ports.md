---
format: aep.planning-md/3
id: story:ingress-unit-ports
kind: story
status: implemented
title: The unit that serves an export is bound to its Interface ports
relations:
- decomposes: epic:architecture-deployment
- informed_by: story:interface-ports
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T22:23:47Z", actor: "human:operator", revision: 2, decided_on: {"recorded":{"test_result":1}}}
- {from: "proposed", to: "active", at: "2026-11-28T22:23:47Z", actor: "human:operator", revision: 3, decided_on: {"recorded":{"test_result":1}}}
- {from: "active", to: "implemented", at: "2026-11-28T22:23:47Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

A bundle binds the unit that serves an export to the Interface ports of `story:interface-ports`
(R124 to R127, the binding half). For each `ingress` entry of the bundle, the unit named there
lists, under `units[].ports`, each Interface port the export's protocol carries and the ingress's
interface uses: `http` gives `architecture.read` when the interface has views,
`architecture.command` and `architecture.actions` when it has commands, and
`architecture.describe`; `event_stream` gives `architecture.feed` when it has feeds; `ui` adds
nothing of its own (it needs `http` and `event_stream` beside it). Each entry is
`{port, part, instances: 1, settings: {ingress, protocol}}`, `part` the part that serves the export
(`control` by default). A server unit is then bound to catalogue ports for every read, command and
feed it answers, with no list written by hand. No ESS change and no contract change: the bundle
derives the entries from the contract's ingress (operations and exports) and `ingress::carries`.

## Scope

- `crates/agenticspec-sim/src/deploy/bundle.rs:470-512` (`ingress`, cited) and `:1415-1440` (unit
  `ports`, cited): the derived entries, sorted with the unit's other ports.
- `crates/agenticspec-sim/src/contract/ingress.rs:50-70` (`PROTOCOLS`, `carries`, cited): read only,
  or a helper from protocol and operation kinds to Interface port names.
- `deploy check` (inferred: `bundle.rs` check path): a unit's Interface ports are the ones its
  ingress entries give (`unit_ports_mismatch`, new refusal).
- `crates/agenticspec-sim/tests/cases/deploy.rs` or a new module `deploy_interface_ports.rs` under
  `tests/cases/` (inferred).
- `bundles/*.yaml`, `bundles/sources.sha256` (generated, `task bundles:generate`).
- `docs/deployment.md` (the `ports` row of a unit), `design/deployment.md` K7 `ports` row,
  `CHANGELOG.md`, `AGENTS.md`.

## Acceptance

- Given `architectures/workstation.yaml` with the default `operator` ingress (`http`,
  `event_stream`, `ui`, `tool`) served by `control` in the core unit, when `deploy bundle` runs, the
  core unit's `ports` hold `architecture.read`, `architecture.command`, `architecture.actions`,
  `architecture.describe` and `architecture.feed`, each with `part: control` and
  `settings: {ingress: operator, protocol: <p>}`. Failing first: that assertion on the bundle.
- Given an ingress with views and feeds only (`authenticated: false`), its serving unit gets
  `architecture.read` and `architecture.feed` and no `architecture.command`.
- Given an export the binding gives to a part of another unit (`ingress.<i>.exports.<p>.part`), the
  ports go to that unit, not to the core.
- Given a written bundle whose unit lost one of these entries, `deploy check` refuses
  `unit_ports_mismatch` naming the unit and the port.
- Given a binding with `ingress: none` in its architecture, the bundle has no Interface port.
- Given the test step, no test runs over 60 s and the step ends within 120 s.

## Not in scope

The `export.<protocol>` capabilities and authenticator refusals of `story:ingress-admission`; the
ports a client (a UI unit) uses; a change of the contract format.

## Delivered

In batch 8 (integration/2026-11-28-f, PR #49, merge 033f7f9).

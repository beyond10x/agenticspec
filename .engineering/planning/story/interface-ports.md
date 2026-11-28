---
format: aep.planning-md/3
id: story:interface-ports
kind: story
status: implemented
title: The runtime UI interface as five Interface ports of the catalogue (R124, R125)
relations:
- decomposes: epic:architecture-contract
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T22:23:46Z", actor: "human:operator", revision: 2, decided_on: {"recorded":{"test_result":1}}}
- {from: "proposed", to: "active", at: "2026-11-28T22:23:46Z", actor: "human:operator", revision: 3, decided_on: {"recorded":{"test_result":1}}}
- {from: "active", to: "implemented", at: "2026-11-28T22:23:46Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

The runtime UI interface (`ui/runtime.openapi.yaml`) is in the port catalogue. `blocks/ports.json`
gains five ports of a new kind `Interface`, one per operation of the interface, each with its
protocol (R124, R125, R126, R127):

| port | wire | protocol |
|---|---|---|
| `architecture.read` | R1, R3: a named view at a scope answers the rows in scope | `ReadView (NotFound \| Rows \| Unauthenticated \| ViewNotServed)` |
| `architecture.command` | R4: a command a principal issues at a scope answers its row or its refusal | `IssueCommand (Accepted \| NotFound \| Refused \| Unauthenticated)` |
| `architecture.feed` | R2: the events at a scope, in order, resumed after a cursor | `ResumeAfter (CursorExpired \| Deliver* \| Unauthenticated) \| Subscribe (Deliver* \| Unauthenticated)` |
| `architecture.actions` | R5: the action set of the signed-in principal | `ReadActions (ActionSet \| NoActionSet \| Unauthenticated)` |
| `architecture.describe` | R6 (`story:source-description`): what the source serves | `Describe (Description \| Unauthenticated)` |

The ports come from one fixed table in the generator, not from a lifecycle: no block entity
waits. They have no `intent_event` and no `waiting_state`; `reports` hold the answers, which are
wire names and never a command of the blocks, so no actor's `may:` and no command's role changes.
`architecture.command` is generic: it binds any command a principal issues through the interface,
also one that is no intent of a port and no report of a Principal port, and one that no block
declares. Unauthenticated is an answer of every port: the interface's authentication is part of
each protocol (R128, port side). Design: owner decisions D1, D2 of batch 8 (cite the decision ids
the planning store records).

## Scope

- `blocks/9-composition/architecture.yaml:171-173` (cited): `PortKind` gets the variant
  `Interface`, and the comment above it says what the kind is. The only ESS change: one synthesis
  run of `blocks/` (about 81 s, cached after), timed before and after.
- `crates/agenticspec-sim/src/contract/ports.rs` (cited): `Kind::Interface`; the table
  (`INTERFACE`: name, protocol, answers); `derive` appends its rows; `sources_digest` hashes the
  table's text after the files, so a change of the table fails `task check:ports` until
  `task ports:generate` runs; the module comment.
- `crates/agenticspec-sim/src/contract/ingress.rs:512` (cited): `ingress_actor_is_implementation`
  stays blind to Interface ports (their reports are no commands); a test holds it.
- `crates/agenticspec-sim/tests/cases/ports.rs`, `crates/agenticspec-sim/tests/cases/ports-expected.yaml`
  (cited): the five rows.
- `blocks/ports.json`, `ui/views/examples/ports.json` (cited, generated); every file that carries
  the ports digest is regenerated in the same change (inferred: `task ports:generate`,
  `task ui:derive`, `task bundles:generate`, the ingress projections, `task docs:generate`; run
  `task catalog:generate` only if its digest reads the ports file, and say which files changed).
- `docs/contract.md` § Ports (cited), `docs/blocks/9-composition/architecture.md` (generated),
  `CHANGELOG.md`, `AGENTS.md` (the `contract/ports.rs` row).

## Acceptance

- Given `blocks/`, when `agenticspec sim ports --blocks blocks --out <file>` runs, the file holds
  40 ports: the 35 of today unchanged byte for byte and the five above, each with `kind:
  Interface`, its protocol and its answers as `reports`. Failing first: a test in
  `tests/cases/ports.rs` that reads `architecture.read` and asserts its kind and protocol.
- Given the committed `blocks/ports.json` and a table edited in code (a test builds the digest with
  a changed row), when `sim ports --check` runs, it fails and names `task ports:generate`.
- Given the regenerated file, the `actors` and `domains` sections are byte-identical to before:
  no command's role changed.
- Given `architectures/workstation.yaml`, when `ui derive` runs on the new ports, its actions are
  the same as before: an Interface port derives no action (`tests/derive/control.rs`).
- Given an ingress whose `plays` names an actor, the ingress check gives the same refusals as
  before (a test with an Interface port present).
- Given the test step, no test runs over 60 s and the step ends within 120 s; synthesis time before
  and after the enum change is in the report.

## Not in scope

Binding a unit to the ports in the bundle (`story:ingress-unit-ports`); the expired-cursor answer
on the wire (`story:feed-cursor-expired`); the describe operation (`story:source-description`); the
`CursorExpired` refusal of the channel block (`story:event-channel`); one port per view or per
command.

## Delivered

In batch 8 (integration/2026-11-28-f, PR #49, merge 033f7f9).

---
format: aep.planning-md/3
id: story:served-names
kind: story
status: implemented
title: A unit's served names filled into its config by the bundle (R129)
relations:
- decomposes: epic:architecture-deployment
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T22:23:47Z", actor: "human:operator", revision: 2, decided_on: {"recorded":{"test_result":1}}}
- {from: "proposed", to: "active", at: "2026-11-28T22:23:47Z", actor: "human:operator", revision: 3, decided_on: {"recorded":{"test_result":1}}}
- {from: "active", to: "implemented", at: "2026-11-28T22:23:47Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

A bundle gives a unit the names it is reached under, so a server that checks the Host of a request
is configured from the bundle and not from a variable written by hand (R129). A value of `env` may
be `{served_names: host_port}`: the bundle resolves it into text, the comma-joined sorted list of
`<unit name>:<port>` for each port the unit serves (each `ingress` entry it serves with a port, the
port of a UI it serves, the port an `upstream` of another unit names for it) and each `address`
the binding gives an export it serves. The unit's name is the name a target resolves inside its
scope (an egress to another unit names that unit, `design/deployment.md` K7). The variable is the
one the program reads, chosen by the binding. Design: owner decision D3 of batch 8.

## Scope

- `crates/agenticspec-sim/src/deploy/config.rs` (cited): `env_value` `:143` and `resolve` `:188`
  take the form `{served_names: host_port}`; the form check `form` `:297` at check takes the
  resolved text; `unit_config_invalid` for another key or value.
- `crates/agenticspec-sim/src/deploy/bundle.rs` (cited): `ingress` `:470` gives the served ports and
  addresses per unit; resolution runs after the ingress entries and UI units exist.
- `deploy check` (`config::check_units`, cited `:356`): the carried text equals what the bundle's
  own `ingress` and `units` give (`unit_config_invalid`).
- `crates/agenticspec-sim/tests/cases/deploy_config.rs` (cited in `AGENTS.md`).
- `docs/deployment.md` (the `env` example at `:85-100`, which today writes the names by hand),
  `design/deployment.md` K20, `CHANGELOG.md`, `AGENTS.md` (the `deploy/config.rs` text of the deploy
  row).

## Acceptance

- Given a binding whose core unit gets `env: {ALLOWED_HOSTS: {served_names: host_port}}`, the
  `operator` ingress on port 8080 and `metrics` on 9090, both served by the core unit, when
  `deploy bundle` runs, the unit's `config.env.ALLOWED_HOSTS` is `core:8080,core:9090`. Failing
  first: that test.
- Given an export with `address: ops.example:443` served by the unit, the text also holds
  `ops.example:443`.
- Given a unit that serves no port, `deploy bundle` refuses `unit_config_invalid` naming the unit
  and the variable (an empty list would allow no Host).
- Given `{served_names: other}`, `deploy bundle` refuses `unit_config_invalid`.
- Given a written bundle whose resolved text was edited, `deploy check` refuses
  `unit_config_invalid`.
- Given a binding that does not use the form, the bundle is the same bytes as before.
- Given the test step, no test runs over 60 s and the step ends within 120 s.

## Not in scope

Names a target adds inside its scope (a namespace-qualified service name): a request to the
translator side, not this repository; a unit member beside `config` for the names; a UI unit's
`env`.

## Delivered

In batch 8 (integration/2026-11-28-f, PR #49, merge 033f7f9).

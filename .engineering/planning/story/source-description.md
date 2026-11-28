---
format: aep.planning-md/3
id: story:source-description
kind: story
status: implemented
title: 'Describe what a source serves: runtime UI operation R6 (R127)'
relations:
- decomposes: epic:view-layer
- informed_by: story:interface-ports
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T22:23:46Z", actor: "human:operator", revision: 2, decided_on: {"recorded":{"test_result":1}}}
- {from: "proposed", to: "active", at: "2026-11-28T22:23:46Z", actor: "human:operator", revision: 3, decided_on: {"recorded":{"test_result":1}}}
- {from: "active", to: "implemented", at: "2026-11-28T22:23:46Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

A source of the runtime UI interface describes what it serves (R127, the describe half). R6,
`GET {source}/api/describe`, answers for the scope: the architecture (`architecture_id`, `name`,
`revision_id`), its parts in scope, each with its path, its instances and the views, commands and
feeds of the blocks of the ports it uses (from the contract and the surface of
`blocks/ports.json`), each marked `served: true|false` by this source; and the ingress the source
answers for, with its operations. A source that has no R6 answers 404, as for R5. This is the
answer `Description` of `architecture.describe` (`story:interface-ports`). The action set of the
same row is already the wire's R5 (`ui/runtime.openapi.yaml:159-173`, `story:action-sets`) and
needs only its port.

## Scope

- `ui/runtime.openapi.yaml` (cited): the path `/api/describe`, operation `describe`, the schema
  `Description`, a paragraph R6 in the description, `x-agentic-runtime` unchanged.
- `crates/agenticspec-ui/src/source.rs` (cited): the fixture source answers R6 from
  `ui/views/source/source.json` and the fixtures it holds (a view with no fixture is
  `served: false`).
- `crates/agenticspec-ui/src/serve.rs`, `crates/agenticspec-ui/src/plane.rs` (inferred): `ui serve`
  answers R6 per ingress from the contract it serves.
- `crates/agenticspec-ui/src/conform.rs` (cited): a check `R6 at <scope>`: the parts equal R3
  `Parts` at the scope, every listed view, command and feed is one of the contract's, and a view
  marked served does not answer `view_not_served` on R1; 404 is skipped.
- `crates/agenticspec-ui/src/runtime.ts` (inferred): the client's `describe()`.
- `crates/agenticspec-ui/tests/` (inferred), `ui/README.md`, `CHANGELOG.md`.

## Acceptance

- Given the fixture source at `{root}/scopes/{architecture_id}/team.lead`, when R6 is read, it
  answers the part `team.lead` only, with the views and commands of its blocks' ports, and its
  `served` marks match the fixtures. Failing first: that test.
- Given the architecture scope, R6 lists every part R3 `Parts` lists, and no other.
- Given a source that lists a view as served and answers `view_not_served` for it on R1, the check
  `R6 at <scope>` fails and names the view.
- Given a source without R6, conformance counts R6 as skipped.
- Given a request with no credentials, R6 answers 401 and no body field `parts`.
- Given the test step, no test runs over 60 s and the step ends within 120 s.

## Not in scope

A UI page that shows the description; R6 in `agenticspec serve`; describing a source other than
the one the scope names.

## Delivered

In batch 8 (integration/2026-11-28-f, PR #49, merge 033f7f9).

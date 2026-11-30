---
format: aep.planning-md/3
id: story:durable-state-readers
kind: story
status: implemented
title: A runtime's durable state names its outside readers
relations:
- decomposes: epic:architecture-deployment
- informed_by: story:durable-state-writers
scope:
- confidence: cited
  path: AGENTS.md
- confidence: cited
  path: CHANGELOG.md
- confidence: cited
  path: blocks/settings.yaml
- confidence: cited
  path: bundles/sources.sha256
- confidence: cited
  path: crates/agenticspec-sim/src/check.rs
- confidence: cited
  path: crates/agenticspec-sim/src/deploy/binding.rs
- confidence: cited
  path: crates/agenticspec-sim/src/deploy/bundle.rs
- confidence: cited
  path: crates/agenticspec-sim/tests/cases/deploy_state.rs
- confidence: cited
  path: crates/agenticspec-sim/tests/cases/settings.rs
- confidence: inferred
  path: docs/blocks/8-place/runtime.md
- confidence: cited
  path: docs/deployment.md
- confidence: inferred
  path: website/static/catalog
revision: 11
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T23:00:44Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-30T10:52:46Z", actor: "human:operator", revision: 10}
- {from: "active", to: "implemented", at: "2026-11-30T14:19:44Z", actor: "human:operator", revision: 11, decided_on: {"recorded":{"test_result":1}}}
---
## Problem

R158 (adopter's R23, G38): an adopter modelling an operations setup, read against main 658f9d7.
Besides its outside writers, a runtime's durable state should name the programs outside it that
read it. Example: a session follows a chat file in the state directory; a guard reads a pick file
before a post.

What is already there, not repeated here:

- `durable_state` and `state_writers` on a runtime part (`blocks/settings.yaml:116-117`;
  `story:durable-state-writers`, implemented): the writers are carried as `writers` in the
  bundle's claim of the `<part>-state` volume (`crates/agenticspec-sim/src/deploy/bundle.rs:1375-1398`,
  `deploy/binding.rs:811-818`), and `sim check` refuses them without `durable_state: true`
  (`crates/agenticspec-sim/src/check.rs:737-741`). Tests:
  `tests/cases/settings.rs:227`, `tests/cases/deploy_state.rs:156`.

What remains: no setting names the readers.

## Outcome

- Runtime setting `state_readers` (a string list, a non-empty list of texts), only beside
  `durable_state: true`: the programs outside the runtime that read its durable state, by name.
- The bundle's claim of the `<part>-state` volume carries them as `readers`, after `writers`; a
  claim of a part that names none has no `readers` key. The claim's access and mount are unchanged:
  the readers are outside the bundle's units, as the writers are.
- `sim check` refuses `state_readers` without `durable_state: true` (`setting_invalid`).

## Scope

- `blocks/settings.yaml`: `state_readers` on `runtime` (after line 117).
- `crates/agenticspec-sim/src/deploy/binding.rs`: `STATE_READERS` and `state_readers`, beside
  `STATE_WRITERS` (`:811-818`).
- `crates/agenticspec-sim/src/deploy/bundle.rs`: `volumes` (`:1375-1398`).
- `crates/agenticspec-sim/src/check.rs`: `beside` (`:737-741`).
- `crates/agenticspec-sim/tests/cases/settings.rs`: one new test, placed right after
  `a_runtime_part_with_durable_state_may_name_the_outside_writers_of_it` (`:226-302`); and
  `tests/cases/deploy_state.rs`.
- `docs/deployment.md`: the claims table (`:364`) and "Durable state" (`:418-437`).
- `AGENTS.md:246`: the crate map names `state_readers` beside `state_writers`.
- Through `task docs:generate`: `docs/blocks/8-place/runtime.md`.
- `website/static/catalog/*/sources.sha256`, rewritten by `task catalog:generate` (they digest
  `check.rs` and `blocks/settings.yaml`); every `result.json` keeps its bytes.
- `bundles/sources.sha256`, generated: rewritten by `task bundles:generate` (it digests every `.rs`
  under `crates/agenticspec-sim/src`, among them `check.rs`, `deploy/binding.rs` and
  `deploy/bundle.rs`).
- `CHANGELOG.md`.

## Shared surfaces

`story:sim-runtime-process-steps` (R155) edits the same `runtime` entry of `blocks/settings.yaml`
(lines 111-122) and `check.rs`: it inserts `process` after `route` (line 122), and adds its two
refusals as new functions after `question_default` (`check.rs:670-694`), called from `settings`.
This story inserts `state_readers` after `state_writers` (line 117) and extends `beside`
(`check.rs:737-765`, its runtime arm at `:739-741`); the two insertions in the entry are five lines
apart and neither story edits the other's function. `story:sim-model-part-price` (R156) adds its
price test to `tests/cases/settings.rs` after `a_shares_setting_maps_parts_to_shares`
(`:182-197`); this story's test goes after
`a_runtime_part_with_durable_state_may_name_the_outside_writers_of_it` (`:226-302`).
`story:sim-model-part-price` and `story:posting-rules` edit other entries of
`blocks/settings.yaml`. The catalog digests and `bundles/sources.sha256` are regenerated once
after the merges.

## Not in this story

- Readers or writers as parts of the architecture: they are programs outside it, so the type is
  `string`, not `part`, as for the writers.
- A port or a lease for a reader; the contract carries no readers.
- What a reader may read: the claim names it and grants it nothing.
- Nothing here is stated in ESS, so no ESS blocker applies.

## Acceptance

Architecture: `crates/agenticspec-sim/tests/cases/deploy/durable_state_unplaceable.architecture.yaml`,
part `flow`.

1. `settings::table().setting("runtime", "state_readers")`: type `Kind::String { list: true }`,
   named `string list`, no default, narrows no port (test in `settings.rs`).
2. `agenticspec sim check` with `flow` `durable_state: true, state_readers: [chat-follower,
   post-guard]`: no refusal.
3. `sim check` with `state_readers: [chat-follower]` and no `durable_state`: refusal
   `setting_invalid` on `flow`, detail "setting `state_readers` is [\"chat-follower\"], expected
   readers of durable state, on a part with `durable_state: true`".
4. `sim check` refuses `setting_invalid` on `flow` for each of `state_readers: []`, `"x"`, `[""]`,
   `["x", 1]`.
5. `deploy bundle` with `flow` `durable_state: true, state_writers: [backup], state_readers:
   [chat-follower, post-guard]` (the base binding of `deploy_state.rs`): the claims of unit `flow`
   are `volumes: [{name: flow-state, access: read_write_once, per_instance: false, writers:
   [backup], readers: [chat-follower, post-guard], mount: /var/lib/flow}]` (test in
   `deploy_state.rs`).
6. Same bundle: `architecture.document.parts.flow.state_readers` is `[chat-follower, post-guard]`,
   and `deploy check` with `bundles/cloudspec-accepts.yaml` admits the bundle read back.
7. A bundle without `state_readers` has no `readers` key (`deploy_state.rs:188-191`, extended).
8. Every committed bundle keeps its bytes (`task slow:bundles`), and every committed
   `website/static/catalog/*/result.json` keeps its bytes: after `task catalog:generate`,
   `git diff --exit-code -- 'website/static/catalog/*/result.json'` exits 0; `task check:docs`
   passes after `task catalog:generate` and `task docs:generate`.
9. `task bundles:generate` rewrites `bundles/sources.sha256`, and `task check:bundles` passes.
   `task check` passes for the steps `test`, `check:bundles`, `check:docs` and `check:rust`. Each
   new test under 5 s.
10. The test step: no test over 60 s, the step within 120 s.

---
format: aep.planning-md/3
id: story:bundle-generator-digest
kind: story
status: implemented
title: The digest of the fixture bundles reads every simulator source
relations:
- decomposes: epic:architecture-deployment
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T00:44:21Z", actor: "human:operator", revision: 2, decided_on: {"recorded":{"test_result":1}}}
- {from: "proposed", to: "active", at: "2026-11-29T00:44:21Z", actor: "human:operator", revision: 3, decided_on: {"recorded":{"test_result":1}}}
- {from: "active", to: "implemented", at: "2026-11-29T00:44:21Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

The digest of the fixture bundles (`bundles/sources.sha256`) moves whenever a source the bundle
writer reads changes, so `check:bundles` cannot pass on stale bundles. Today
`crates/agenticspec-sim/src/deploy/fixtures.rs:31` `GENERATOR` lists 13 files by hand and omits
files the bundles depend on (found in batch 7: `settings.rs`, `check.rs`; batch 8 added
`contract/ports.rs` reach through `ingress::INTERFACE_PORTS`).

## Scope

- `crates/agenticspec-sim/src/deploy/fixtures.rs` (`GENERATOR`, `sources`, cited :31, :229).
- Choose the smallest rule that cannot drift: digest every `.rs` file under
  `crates/agenticspec-sim/src/` (and the files of other crates the writer reaches, if any), or keep a
  list and add a test that fails when a module the bundle code uses is not in it. Prefer the first
  unless it makes `check:bundles` fail on unrelated edits so often that the slow lane runs on most
  changes; say which you took and why.
- `bundles/sources.sha256` (regenerated), AGENTS.md row of `deploy/fixtures.rs`.

## Acceptance

- Failing first: a test that edits (in a scratch copy, or by computing the digest with one source
  file's bytes changed) `settings.rs` or `check.rs` and expects the digest to change; red on main.
- `task check` green; `check:bundles` time before/after named.

## Not in scope

The UI sources digest (`UI_SOURCES`), the catalog digest.

## Delivered

In batch 9 (integration/2026-11-29-c, PR #51, merge 0e5f242).

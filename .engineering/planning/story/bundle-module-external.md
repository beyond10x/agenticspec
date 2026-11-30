---
format: aep.planning-md/3
id: story:bundle-module-external
kind: story
status: implemented
title: A binding names a nested module as one external part
relations:
- decomposes: epic:architecture-deployment
- informed_by: story:architecture-references
- depends_on: story:module-requirements
- depends_on: story:time-source-block
scope:
- confidence: cited
  path: CHANGELOG.md
- confidence: cited
  path: crates/agenticspec-sim/src/deploy
- confidence: inferred
  path: crates/agenticspec-sim/src/nest.rs
- confidence: cited
  path: crates/agenticspec-sim/tests
revision: 15
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T23:22:44Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-30T01:25:39Z", actor: "human:operator", revision: 14}
- {from: "active", to: "implemented", at: "2026-11-30T06:37:19Z", actor: "human:operator", revision: 15, decided_on: {"recorded":{"test_result":1}}}
---
## Problem

R164 (an adopter modelling an operations setup, read against main 658f9d7; its Q5, N11): `agenticspec deploy bundle` refuses an architecture part of a nested
module in `packing.external` (`external: [work]`: "`work` is not a part of the document"); the
binding must list every flattened part (`work.inbox`, `work.on_task`, ... `work.route_sonnet`),
so swapping the module also changes the binding.

## Outcome

An architecture-part name in `packing.external` and in `units[].parts` expands to its flattened
parts. A swapped module with the same border (the same ports and link ends seen from outside the
module) needs no binding change.

## Acceptance

The test fixture is a nested module `work` of 9 parts, written for this story under
`crates/agenticspec-sim/tests/`, and a second module `work` with other inner parts and the same
border (the same ports and link ends seen from outside the module). Two bindings use the module
name, each placing every part outside the module in one unit `{name: rest, kind: core}`: binding E
with `external: [work]`, binding U with a second unit `{name: work, kind: agent, parts: [work]}`.
A module name
expands to its flattened parts in the order the flattened document lists them (`nest::flatten`);
each reference binding lists the flattened parts in that order. Checks 1 to 3 compare
`packing.digest` of the bundle: the digest of the resolved packing (`packing.document`, its
`units` with their parts and its `external` parts, `deploy/packing.rs` `to_value`).

1. External: `deploy bundle` with binding E exits 0, and its `packing.digest` equals that of the
   binding listing the 9 flattened parts as external.
2. Units: `deploy bundle` with binding U exits 0, and its `packing.digest` equals that of the
   binding listing the 9 flattened parts in that unit.
3. Swap: with the second module in place of the first, `deploy bundle` with binding E and with
   binding U (both files unchanged) each exits 0, and each `packing.digest` equals that of the
   binding listing the second module's flattened parts in the same place.
4. As written: in the bundles of checks 1 and 2, `binding.document` equals binding E and binding
   U as parsed from their files (the module name, not the expanded parts).

Each test under 5 s; builds and tests through `slot` on the build node.

## Scope

- `crates/agenticspec-sim/src/deploy/packing.rs`, `deploy/binding.rs`, `nest.rs` (uses the
  expansion helper story:module-requirements writes there; ordered after it).
- Order: after story:module-requirements (`nest.rs`) and story:time-source-block
  (`deploy/packing.rs`, which matches parts by kind name).
- `crates/agenticspec-sim/tests`, `CHANGELOG.md`.

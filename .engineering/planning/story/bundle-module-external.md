---
format: aep.planning-md/3
id: story:bundle-module-external
kind: story
status: proposed
title: A binding names a nested module as one external part
relations:
- decomposes: epic:architecture-deployment
- informed_by: story:architecture-references
scope:
- confidence: cited
  path: CHANGELOG.md
- confidence: cited
  path: crates/agenticspec-sim/src/deploy
- confidence: cited
  path: crates/agenticspec-sim/tests
revision: 5
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T23:22:44Z", actor: "human:operator", revision: 2}
---
## Problem

R164 (an adopter modelling an operations setup, read against main 658f9d7; its Q5, N11): `agenticspec deploy bundle` refuses an architecture part of a nested
module in `packing.external` (`external: [work]`: "`work` is not a part of the document"); the
binding must list every flattened part (`work.inbox`, `work.on_task`, ... `work.route_sonnet`),
so swapping the module also changes the binding.

## Outcome

An architecture-part name in `packing.external` and in `units[].parts` expands to its flattened
parts. A swapped module with the same border needs no binding change.

## Acceptance

A binding with `external: [work]` bundles to the same digest as the one listing the 9 flattened
parts; after swapping the module the same binding bundles without change.

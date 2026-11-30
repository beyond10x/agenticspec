---
format: aep.planning-md/3
id: story:module-link-cycles
kind: story
status: implemented
title: sim check refuses a cycle of links through the borders of nested modules
relations:
- decomposes: epic:simulator-and-search
- informed_by: story:architecture-references
scope:
- confidence: cited
  path: CHANGELOG.md
- confidence: cited
  path: crates/agenticspec-sim/src/check.rs
- confidence: cited
  path: crates/agenticspec-sim/src/nest.rs
- confidence: cited
  path: crates/agenticspec-sim/tests
revision: 8
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T23:22:42Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T23:22:42Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-30T06:21:51Z", actor: "human:operator", revision: 8, decided_on: {"recorded":{"test_result":1}}}
---
## Problem

R161 (an adopter modelling an operations setup, read against main 658f9d7; its Q2, N8): `sim check` refuses a cycle of `ref`s between nested architectures
(`crates/agenticspec-sim/src/nest.rs`, `nested_cycle`), but not a cycle of links through two or
more nested modules' borders: module A's `workers` posts to module B's `inbox` and B's
`workers` posts back to A's `inbox`.

## Outcome

A policy `module_link_cycles: refuse` is checked over the flattened graph, grouped by module: a
cycle of links that runs through the borders of two or more nested modules is refused with a code
that names the modules. Without the policy nothing changes.

## Acceptance

Under the policy, the A/B example is refused with a code naming both modules; a chain A -> B is
accepted; architectures without the policy check as before. Each test under 5 s.

---
format: aep.planning-md/3
id: story:module-requirements
kind: story
status: proposed
title: A requirement on a nested module reads the sum over its parts
relations:
- decomposes: epic:simulator-and-search
- informed_by: story:architecture-references
scope:
- confidence: cited
  path: CHANGELOG.md
- confidence: cited
  path: crates/agenticspec-sim/src/requirements.rs
- confidence: cited
  path: crates/agenticspec-sim/tests
revision: 5
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T23:22:43Z", actor: "human:operator", revision: 2}
---
## Problem

R162 (an adopter modelling an operations setup, read against main 658f9d7; its Q3, N9): a requirement names one part (`work.workers`); a requirement on a part
inside a module (`work.verifier`) refuses every variant without that part. A cap on a module's
spend as a whole, such as `cost_usd <= 150`, cannot be written.

## Outcome

A requirement whose `part:` names an architecture part (a nested module) reads the sum of its
flattened parts' KPI values where the KPI is additive, and refuses a non-additive KPI there with a
named reason.

## Acceptance

A requirement `cost_usd <= 150` on the module part holds for the module with and without a
verifier, and its value equals the sum of its parts' `cost_usd` in `result.json`.

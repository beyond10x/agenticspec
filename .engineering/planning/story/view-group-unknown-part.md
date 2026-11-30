---
format: aep.planning-md/3
id: story:view-group-unknown-part
kind: story
status: implemented
title: sim check refuses a view group that names a missing part
relations:
- decomposes: epic:view-layer
- informed_by: story:architecture-ui
scope:
- confidence: cited
  path: CHANGELOG.md
- confidence: cited
  path: crates/agenticspec-sim/src/check.rs
- confidence: cited
  path: crates/agenticspec-sim/tests
revision: 7
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T23:56:10Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T23:56:10Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-30T06:21:51Z", actor: "human:operator", revision: 7, decided_on: {"recorded":{"test_result":1}}}
---
## Problem

R165 (an adopter modelling an operations setup, read against main 658f9d7): `agenticspec sim check`
accepts an architecture whose `view:` key has a group naming a part the document does not have. The
derived operator UI (`agenticspec ui derive`, story:architecture-ui) then has a group with a hole,
and nothing names the typo. A defect, taken ahead of features.

## Outcome

`sim check` refuses a view group that names a part the document (with its nested architectures
flattened) does not have, with a refusal that names the group and the missing part. A document whose
groups name only its parts checks as before.

## Acceptance

A test document with a view group naming a missing part is refused with a code and a message naming
both; every committed architecture still checks. Each test under 5 s; builds and tests through
`slot`.

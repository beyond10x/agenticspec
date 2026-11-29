---
format: aep.planning-md/3
id: story:unmapped-l8-10
kind: story
status: implemented
title: UNMAPPED notes of layers 8-10 closed, limited or decided
relations:
- decomposes: epic:building-blocks
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T11:08:36Z", actor: "human:operator", revision: 2, decided_on: {"recorded":{"test_result":1}}}
- {from: "proposed", to: "active", at: "2026-11-29T11:08:36Z", actor: "human:operator", revision: 3, decided_on: {"recorded":{"test_result":1}}}
- {from: "active", to: "implemented", at: "2026-11-29T11:08:37Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

The UNMAPPED notes of layers 8-10 are closed, cite their ESS limit, or are listed as owner decisions. Each UNMAPPED note in these files is closed with a scenario that failed first, re-worded to name its ESS 0.99.17 limit (with a repro under design/ess-repro/ where new), or listed as an owner decision with options; the ESS-ENTITY-019 implied_relation warnings in these files are removed.

## Files

- blocks/8-place/*.yaml, blocks/9-composition/*.yaml, blocks/10-evaluation/*.yaml
- Known: architecture.yaml says a store of agentic.store is no part kind and Carries has no Event (hardening pass 1: story architecture-store-and-bus); check the planning store (`aep plan artifact list --ref` / `show story:architecture-store-and-bus`) before acting and report what it says.

## Not in scope

Layers 1-7 (parallel stories).

## Delivered

In batch 12 (integration/2026-11-29-f, PR #57, merge de16166). 1 closed (queue order), 8 limits, 21 owner decisions (answered, defaults; D34 = A goes to story event-channel then architecture-store-and-bus).

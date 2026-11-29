---
format: aep.planning-md/3
id: story:unmapped-l5-7
kind: story
status: implemented
title: UNMAPPED notes of layers 5-7 closed, limited or decided
relations:
- decomposes: epic:building-blocks
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T11:08:35Z", actor: "human:operator", revision: 2, decided_on: {"recorded":{"test_result":1}}}
- {from: "proposed", to: "active", at: "2026-11-29T11:08:35Z", actor: "human:operator", revision: 3, decided_on: {"recorded":{"test_result":1}}}
- {from: "active", to: "implemented", at: "2026-11-29T11:08:35Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

The UNMAPPED notes of layers 5-7 are closed, cite their ESS limit, or are listed as owner decisions. Each UNMAPPED note in these files is closed with a scenario that failed first, re-worded to name its ESS 0.99.17 limit (with a repro under design/ess-repro/ where new), or listed as an owner decision with options; the ESS-ENTITY-019 implied_relation warnings in these files are removed.

## Files

- blocks/5-work/*.yaml, blocks/6-governance/*.yaml, blocks/7-collaboration/*.yaml
- blocks/components.yaml only where a closed note needs it (name it in the report).

## Not in scope

Layers 1-4 and 8-10 (parallel stories).

## Delivered

In batch 12 (integration/2026-11-29-f, PR #57, merge de16166). 1 closed, 4 closed in part, 3 limits, 21 owner decisions (answered, defaults; D62 = B goes to story trigger-subject-key).

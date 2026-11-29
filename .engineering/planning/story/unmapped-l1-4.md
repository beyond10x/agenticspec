---
format: aep.planning-md/3
id: story:unmapped-l1-4
kind: story
status: implemented
title: UNMAPPED notes of layers 1-4, spec and studio closed, limited or decided
relations:
- decomposes: epic:building-blocks
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T11:08:34Z", actor: "human:operator", revision: 2, decided_on: {"recorded":{"test_result":1}}}
- {from: "proposed", to: "active", at: "2026-11-29T11:08:35Z", actor: "human:operator", revision: 3, decided_on: {"recorded":{"test_result":1}}}
- {from: "active", to: "implemented", at: "2026-11-29T11:08:35Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

The UNMAPPED notes of layers 1-4, spec/ and studio/ are closed, cite their ESS limit, or are listed as owner decisions. Each UNMAPPED note in these files is closed with a scenario that failed first, re-worded to name its ESS 0.99.17 limit (with a repro under design/ess-repro/ where new), or listed as an owner decision with options; the ESS-ENTITY-019 implied_relation warnings in these files are removed.

## Files

- blocks/1-principals/*.yaml, blocks/2-intelligence/*.yaml, blocks/3-capability/*.yaml, blocks/4-agent/*.yaml
- spec/domains/*.yaml, studio/domains/*.yaml, studio/components.yaml, studio/studio.ui.yaml
- Known from hardening pass 1: studio.draft.ArchiveDraft is in no component accepts list and no actor may issue it; studio.evaluation is served by no component; the studio caller header is unauthenticated (decision: A accept the header for a local tool, B a server-issued token for the agent channel); store DeleteRecord without approval (decision: A a wait-for-approval state in store, B an authority approval drives the delete through a binding).

## Not in scope

Layers 5-10 (parallel stories).

## Delivered

In batch 12 (integration/2026-11-29-f, PR #57, merge de16166). 1 closed, 21 name their ESS limit, 20 owner decisions (answered 2026-11-29, defaults).

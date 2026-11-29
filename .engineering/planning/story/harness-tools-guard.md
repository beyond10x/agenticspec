---
format: aep.planning-md/3
id: story:harness-tools-guard
kind: story
status: implemented
title: RequestToolCall refuses a tool its agent revision does not list
relations:
- decomposes: epic:building-blocks
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T15:38:37Z", actor: "human:operator", revision: 2, decided_on: {"recorded":{"test_result":1}}}
- {from: "proposed", to: "active", at: "2026-11-29T15:38:37Z", actor: "human:operator", revision: 3, decided_on: {"recorded":{"test_result":1}}}
- {from: "active", to: "implemented", at: "2026-11-29T15:38:37Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

A tool call names only a tool its agent revision lists: `RequestToolCall` refuses a tool the
revision's `tools` list does not name. Hardening pass 2 (finding: a tool call with no grant) left
this open because ESS 0.99.2-0.99.17 synthesis arranged a revision without the tool; ESS 0.99.19
fixes that synthesis defect (a guard over one related row that reads the input naming a second
row).

## Scope

- `blocks/4-agent/harness.yaml`: the guard and its named refusal on `RequestToolCall`; remove the
  gap note that says it waits for ESS.
- `design/ess-repro/synth-list-names-other-row/`: run it on 0.99.19; if it passes, say so in its
  header (fixed in 0.99.19), keep the files.
- Authored scenario: a tool the revision lists is requested (accepted); a tool it does not list is
  refused.
- `sim check` parity if the simulator reads tool calls (the sim-check-block-parity tests).

## Acceptance

- The authored scenario fails first (the outcome is not declared), passes after.
- Blocks synthesis keeps every tool-call scenario it had (no scenario lost; count before and after).
- `slot --timeout 30m task check` green.

## Not in scope

Other harness notes.

## Delivered

In batch 13 (integration/2026-11-29-g, PR #58, merge bcff948673b805957f2ef502748cfe97a7a0e25f). RequestToolCall refuses tool-not-listed.

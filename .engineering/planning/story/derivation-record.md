---
format: aep.planning-md/3
id: story:derivation-record
kind: story
status: implemented
title: A block records what a draft or run was derived from, and marks it when that changes
relations:
- decomposes: epic:building-blocks
scope:
- confidence: cited
  path: blocks
- confidence: cited
  path: docs/blocks
revision: 6
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T22:53:01Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-30T06:10:46Z", actor: "human:operator", revision: 5}
- {from: "active", to: "implemented", at: "2026-11-30T06:10:50Z", actor: "human:operator", revision: 6, decided_on: {"recorded":{"test_result":1}}}
---
## Problem

R130 (an adopter designing an architecture on main 658f9d7): no entity of the blocks holds a
derivation, a decision from which drafts and runs follow. When the decision is changed, nothing
marks what followed from it, so a draft written under the old answer stays as it is.

## Outcome

A block records a derivation: the decision (or other input) a draft, a run or another derivation
was made from. Changing the decision marks every artifact derived from it, directly or through
other derivations, for revision; a scenario shows the mark reaching the second step.

## Acceptance

`ess specify validate` and `task check:blocks` pass; authored scenarios show a draft derived from a
decision, the decision changed, and the draft and a run derived from it marked for revision.

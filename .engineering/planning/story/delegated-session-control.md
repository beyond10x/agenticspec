---
format: aep.planning-md/3
id: story:delegated-session-control
kind: story
status: proposed
title: A delegate controls another session, and a delegated act names its subject
relations:
- decomposes: epic:building-blocks
- informed_by: story:governance-types
scope:
- confidence: cited
  path: blocks/1-principals/delegation.yaml
- confidence: cited
  path: blocks/4-agent/harness.yaml
- confidence: cited
  path: blocks/scenarios/delegation
- confidence: cited
  path: blocks/scenarios/harness
revision: 3
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T23:00:35Z", actor: "human:operator", revision: 2}
---
## Problem

R136 (adopter's R1, G1, G37): an adopter modelling an operations setup, read against main 658f9d7.
A delegate that may stop, restart, brief or type into another session, or commit and push, has no
action for it, and a recorded delegated act does not say what it acted on. Example: an owner
delegates "control sessions" to an operator session; the operator stops session S2 and restarts it
with a written brief. `DelegatedAction` is `[AnswerQuestions, Approve, Merge, Publish]`
(`blocks/1-principals/delegation.yaml:37-39`), and `EndSession` checks no caller
(`blocks/4-agent/harness.yaml:1030`).

## Outcome

- `DelegatedAction` gains `ControlSession`, `Commit`, `Push`.
- `DelegatedActionTaken` gains `subject` (kind and id).
- `RecordRestart` takes `brief: Content` and `ordered_by: PrincipalId`.
- `EndSession` and `RecordRestart` refuse a caller that is neither the session's own principal nor
  the delegate of an active `ControlSession` delegation from it (`NotPermittedToControl`).

Blocked in part by an ESS limit: a caller attribute in a related-row guard (the caller half of
`NotPermittedToControl`; the block's note at `harness.yaml:1283-1291` names ESS-COMMAND-003 and
ESS-COMMAND-009); routed to ESS by the owner's operator.

## Acceptance

- Scenario `control-session-under-delegation`: owner O grants delegate D `ControlSession`; D ends
  O's session S2: `ended`, and `DelegatedActionTaken` names S2. Agent E with no such delegation
  ends S2: refused `NotPermittedToControl`. D records a restart of S2 with a brief: the restart row
  holds the brief and `ordered_by = O`.
- `ess specify validate --path blocks --strict-requires` and `task check:blocks` pass.

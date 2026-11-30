---
format: aep.planning-md/3
id: story:delegated-session-control
kind: story
status: implemented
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
revision: 7
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T23:00:35Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-30T04:41:20Z", actor: "human:operator", revision: 6}
- {from: "active", to: "implemented", at: "2026-11-30T06:37:19Z", actor: "human:operator", revision: 7, decided_on: {"recorded":{"test_result":1}}}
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
- `ActUnderDelegation` takes `subject` (kind and id), and `DelegatedActionTaken` carries it.
- `EndSession` and `RecordRestart` take `requested_by: PrincipalId`, the principal that asks;
  `agentic.harness.SessionEnded` and the restart row carry it.
- `RecordRestart` takes `brief: Content` and `ordered_by: PrincipalId`.

Not in this story: refusing a `requested_by` that is neither the session's own principal nor the
delegate of an active `ControlSession` delegation (`NotPermittedToControl`). It needs a caller value
in a related-row guard, which ESS refuses today (ESS-COMMAND-003, ESS-COMMAND-009; the block's note
at `harness.yaml:1283-1291`). It is recorded as a blocker on this story's follow-up and routed to ESS
by the owner's operator.

## Acceptance

1. Scenario `control-session-under-delegation`, step 1: owner O grants delegate D
   `ControlSession`; D (`requested_by: D`) ends O's session S2: the session is `ended` and
   `agentic.harness.SessionEnded.requested_by` is D.
2. Same scenario, step 2: D records the act with `ActUnderDelegation` (action `ControlSession`,
   subject S2 of kind `harness_session`): `DelegatedActionTaken` names subject S2 (kind
   `harness_session`).
3. Same scenario, step 3: D records a restart of S2 with a brief and `ordered_by: O`: the restart row
   holds the brief, `ordered_by = O` and `requested_by = D`.
4. Scenario `delegated-actions-listed`: `GrantDelegation` accepts each of `ControlSession`, `Commit`
   and `Push` as its action.
5. `ess specify validate --path blocks --strict-requires` and `task check:blocks` pass.

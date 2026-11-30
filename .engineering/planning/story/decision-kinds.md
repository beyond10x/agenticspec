---
format: aep.planning-md/3
id: story:decision-kinds
kind: story
status: implemented
title: 'Decision kinds set by policy: a reserved decision never defaults'
relations:
- decomposes: epic:building-blocks
- depends_on: story:question-default-optional
- informed_by: story:governance-types
scope:
- confidence: cited
  path: blocks/7-collaboration/question.yaml
- confidence: cited
  path: blocks/scenarios/question
- confidence: cited
  path: blocks/settings.yaml
- confidence: cited
  path: crates/agenticspec-sim/src/settings.rs
- confidence: cited
  path: crates/agenticspec-sim/tests
revision: 7
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T23:00:36Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-30T05:15:59Z", actor: "human:operator", revision: 6}
- {from: "active", to: "implemented", at: "2026-11-30T06:37:19Z", actor: "human:operator", revision: 7, decided_on: {"recorded":{"test_result":1}}}
---
## Problem

R138 (adopter's R3, G7, G18): an adopter modelling an operations setup, read against main 658f9d7.
Some decisions must never take a default on silence, and which ones is set by policy, not by the
asker. Example: kinds `money`, `secrets`, `architecture` never default; kind `routine` defaults to
its recommended option after 15 minutes; an owner's answer after 15 minutes is still taken while no
default was taken yet. `QuestionKind` is `[Choice, Approval]`
(`blocks/7-collaboration/question.yaml:44-46`), and the holder of the decision is UNMAPPED
(`question.yaml:91`).

The regression part (question part settings `default` and `default_after` optional again,
`default_option` and `deadline` Optional, `TakeDefault` refusing a question without a default) is
fixed by `story:question-default-optional`. `story:governance-types` gap 6 asks for a question kind
that never defaults; this story is the form it takes.

## Outcome

- Entity `DecisionKind` (name, `no_default: Boolean`, `answer_until_default: Boolean`,
  `recommended_separate: Boolean`, `proof: Optional<Proof>`), created by `RegisterDecisionKind`.
  Only a new actor `agentic.question.Policy` may issue it (an actor grant of the block, as the
  `Asker` actor's `may:` list does; no caller guard), so the asker cannot set the kind's rules.
- `Ask` takes `decision_kind: Optional<DecisionKindId>`; `default_option` and `deadline` stay
  optional (`story:question-default-optional`), and `Ask` refuses a default on a `no_default` kind
  (`DefaultForbiddenForKind`).
- `TakeDefault` refuses a question of a `no_default` kind (`NoDefaultForKind`).
- `Answer` takes an answer past the deadline when the kind says `answer_until_default` and no
  default was taken; without such a kind the existing `answer-after-deadline` refusal stands.
- Question part setting `decision_kind`, checked by `sim check`.

This story owns `story:governance-types` gap 6 (a question kind that never defaults); that gap's
acceptance moves here.

## Acceptance

1. Scenario `reserved-never-defaults`, step 1: `RegisterDecisionKind` K with `no_default: true` by
   the `Policy` actor; `Ask` Q of kind K at T0 with no default and no deadline: `asked`.
2. Same scenario, step 2: `TakeDefault` on Q at T0 + 1 day: refused `NoDefaultForKind`.
3. Same scenario, step 3: the `Questions` view read after step 2 shows Q in state `Open`.
4. Scenario `reserved-kind-refuses-a-default`: `Ask` of kind K with `default_option` set: refused
   `DefaultForbiddenForKind`.
5. Scenario `kind-registered-by-policy-only`: `RegisterDecisionKind` K2 issued with actor
   `agentic.question.Asker` is not accepted (the runner's refusal of a command outside the actor's
   `may:` list), and the `DecisionKinds` view read after it holds no K2.
6. Scenario `late-answer-until-default`: kind R with `answer_until_default: true`; `Ask` Q of kind
   R at T0 with default option `a` and deadline T0 + 15 min; `Answer` at T0 + 20 min with option `b`
   and no `TakeDefault` before: `answered`, Q in state `Answered` with option `b`.
7. The existing scenario `answer-after-deadline` (no decision kind) passes unchanged.
8. `sim check` accepts a test architecture under `crates/agenticspec-sim/tests/` whose question part `decision` has
   `decision_kind: money` and no `default`, when the architecture declares kind `money` with
   `no_default: true`.
9. `sim check` refuses the same part when kind `money` is not declared (`decision_kind_unknown`).
10. `task check:blocks` passes (it runs `ess specify validate --path blocks --strict-requires`).
11. The test step: no test over 60 s, the step within 120 s.

---
format: aep.planning-md/3
id: story:decision-kinds
kind: story
status: proposed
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
revision: 3
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T23:00:36Z", actor: "human:operator", revision: 2}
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
  `recommended_separate: Boolean`, `proof: Optional<Proof>`), registered by a policy actor, not the
  asker.
- `Question.decision_kind`; `default_option` and `deadline` required unless the kind says
  `no_default`.
- `TakeDefault` refuses a question of a `no_default` kind (`NoDefaultForKind`).
- `Answer` takes an answer past the deadline when the kind says `answer_until_default` and no
  default was taken.
- Question part setting `decision_kind`.

## Acceptance

- Scenario `reserved-never-defaults`: kind K `no_default`; ask Q of kind K with no default;
  `TakeDefault` after any time: refused `NoDefaultForKind`; Q stays Open.
- Scenario `late-answer-until-default`: kind R `answer_until_default`; `Answer` after the deadline
  and before `TakeDefault`: `answered`.
- `sim check` accepts a question part without `default` that names a `no_default` kind.
- `ess specify validate --path blocks --strict-requires` and `task check:blocks` pass; tests through
  `slot`, no test over 60 s, the test step within 120 s.

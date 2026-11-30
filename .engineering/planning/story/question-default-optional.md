---
format: aep.planning-md/3
id: story:question-default-optional
kind: story
status: implemented
title: A question part may again have no default; TakeDefault refuses a question without one
relations:
- decomposes: epic:building-blocks
scope:
- confidence: cited
  path: CHANGELOG.md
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
revision: 5
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T23:00:34Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T23:00:34Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-30T06:10:55Z", actor: "human:operator", revision: 5, decided_on: {"recorded":{"test_result":1}}}
---
## Problem

R138 (adopter's R3, G7, G18), regression part: an adopter modelling an operations setup, read
against main 658f9d7. Since `ac474742` a question part must carry `default` and `default_after`
(`blocks/settings.yaml:167-168`, `required: true`), and a question's `default_option` and
`deadline` are required (`blocks/7-collaboration/question.yaml:66-69`). A decision that must never
take a default on silence cannot be written at all; before `ac474742` the part settings were
optional.

## Outcome

- Question part settings `default` and `default_after` are optional again; a part without them is
  accepted by `sim check`.
- `agentic.question.Question.default_option` and `deadline` are `Optional`.
- `TakeDefault` refuses a question that has no default, by a named error.
- The rest of the adopter's request (decision kinds) is `story:decision-kinds`.

## Acceptance

- `sim check` accepts a question part without `default` and `default_after`; a case in
  `crates/agenticspec-sim/tests` holds it.
- Authored scenario: a question asked with no default option and no deadline is Open;
  `TakeDefault` on it is refused by name and it stays Open; `Answer` answers it.
- A question asked with a default still takes it on `TakeDefault` after its deadline.
- `ess specify validate --path blocks --strict-requires` and `task check:blocks` pass. Builds and
  tests through `slot`; no test over 60 s, the test step within 120 s, a pool job over 10 minutes
  is killed.

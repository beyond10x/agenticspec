---
format: aep.planning-md/3
id: story:presence-and-control-acts
kind: story
status: implemented
title: A subscription's online window, stored, and a control act joined to what it produced
relations:
- decomposes: epic:building-blocks
scope:
- confidence: cited
  path: blocks/0-foundation/shared.yaml
- confidence: cited
  path: blocks/7-collaboration/channel.yaml
- confidence: cited
  path: blocks/7-collaboration/question.yaml
- confidence: cited
  path: blocks/ess-inputs.yaml
- confidence: inferred
  path: blocks/ports.json
- confidence: cited
  path: blocks/scenarios/channel
- confidence: inferred
  path: docs/blocks/7-collaboration/channel.md
- confidence: inferred
  path: docs/blocks/7-collaboration/question.md
- confidence: inferred
  path: ui/views
revision: 14
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T23:00:41Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-30T10:30:47Z", actor: "human:operator", revision: 13}
- {from: "active", to: "implemented", at: "2026-11-30T14:19:43Z", actor: "human:operator", revision: 14, decided_on: {"recorded":{"test_result":1}}}
---
## Problem

R151 (adopter's R16, G9, G14): an adopter modelling an operations setup, read against main
658f9d7. "Online" is a stated window after the last heartbeat; a person's click on a control page
names the run, task, question or decision it produced. Example: heartbeat every 30 s, online for
120 s; a Retry click produces run R.

- A subscription records its last heartbeat (`Subscription.last_beat_at`, set by `Beat`,
  `blocks/7-collaboration/channel.yaml:305-309`, `:1219-1262`); whether it is online is a reader's
  threshold over that instant, and no subscription states its window.
- No entity joins a control post to what the click produced.

Batch p added nothing here; `story:posting-rules` and `story:message-origin-checks` change other
parts of `channel.yaml` and are stopped by `ess-blocker:caller-in-related-guard`.

## Outcome

The window, stored:

- `Subscription` gains `online_for_seconds: Optional<Integer>`: the window after the last
  heartbeat in which the party counts as online; absent, the reader's own threshold. The summary of
  `last_beat_at` says so.
- `Subscribe` takes it as an optional input and sets it in `subscribed`. A window below 1 s is
  refused: outcome `online-window-not-positive`, input-only `when:` over
  `all: [defined(online_for_seconds), online_for_seconds < 1]`, declared after
  `party-not-the-caller` and before `unknown-channel`; new error `OnlineWindowNotPositive` (field
  `online_for_seconds`).
- `Subscribed` and the `Subscriptions` view gain `online_for_seconds`.

A control act, recorded by one channel command from the ids the click produced:

- New identity `agentic.shared.ControlActId`; new entity `agentic.channel.ControlAct`
  (`post_id: agentic.shared.PostId`, the control post clicked; `party: agentic.channel.PartyId`,
  who clicked; `task_id: Optional<agentic.shared.TaskId>`; `run_id:
  Optional<agentic.shared.RunId>`; `decision_id: Optional<agentic.shared.DecisionId>`;
  `asked_question: Boolean`, the click asked a question, which names this act (below);
  `acted_at: Timestamp`), relations `references` `Post`, `agentic.work.Task`, `agentic.work.Run`
  (layer 5) and `agentic.authority.Decision` (layer 6), lifecycle `Recorded` only.
- New command `RecordControlAct` (actor `Participant`; inputs `post_id`, `party`, `task_id`,
  `run_id`, `decision_id`, `asked_question: Optional<Boolean>`, `at`; sets
  `asked_question: {input: asked_question, else: false}`), outcomes in this declared order:
  - `party-not-the-caller`: `party != caller.party`, the existing error `NotTheCaller`;
  - `produced-nothing`: input-only `when:` over
    `all: [not defined(task_id), not defined(run_id), not defined(decision_id), any: [not
    defined(asked_question), asked_question == false]]`, new error `ControlActProducedNothing`;
  - `unknown-post`: `when_related` via `input.post_id`, `exists: false`, the existing error
    `UnknownPost`;
  - `recorded`: creates the act and emits `ControlActRecorded` (`control_act_id`, `post_id`,
    `task_id`, `run_id`, `decision_id`).
- New view `ControlActs` (every field).
- The runtime that carried out the click (a `StartRun`, a `CreateTask`, an `ApproveDecision`)
  records the act afterwards with the ids those commands produced. No command of `agentic.work`
  (layer 5) or `agentic.authority` (layer 6) names a post or writes a channel row: that would read
  upward, which `scripts/check-layers.sh` rule 1 refuses.

The question a click asked, joined from the question's side (`agentic.question`,
`blocks/7-collaboration/question.yaml`, layer 7):

- `agentic.question.Question` gains `control_act_id: Optional<agentic.shared.ControlActId>`
  (relation `produced_by`, `references` `agentic.channel.ControlAct`): the click that asked it.
  `Ask` takes it as an optional input and sets it in `asked`; `QuestionAsked` and the `Questions`
  view gain it.
- Why this direction: `agentic.question` already depends on `agentic.channel`
  (`question.yaml:99-101`, `channel.PartyId`), so a `QuestionId` on `ControlAct` would make the two
  layer-7 blocks depend on each other (rule 5). The question naming the act adds no new edge:
  `agentic.channel` reads nothing of `agentic.question`.
- Order: the runtime records the act first, with `asked_question: true` and whatever else the
  click produced, and asks the question with the `control_act_id` that `ControlActRecorded`
  carries. `Ask` does not check that the act exists, as `RecordControlAct` does not check its ids.

`ess specify validate --strict-requires` (0.99.22) accepted both parts on a copy of the blocks, and
`scripts/check-layers.sh` passed on it. With `ControlActId`, the `ControlAct` entity and
`Question.control_act_id` with its relation and `Ask` input added to a second copy,
`scripts/check-layers.sh` passed: `agentic.question -> agentic.channel` only, no cycle.

## Scope

- `blocks/7-collaboration/channel.yaml`: the field, input, outcome, errors, event fields, entity,
  command, event, view, the `Participant` actor's `may` list and the block summary.
- `blocks/0-foundation/shared.yaml`: `ControlActId`.
- `blocks/7-collaboration/question.yaml`: the field, relation, `Ask` input, event field and view
  field above.
- Authored scenarios under `blocks/scenarios/channel`, listed in `blocks/ess-inputs.yaml`.
- Generated files through `task docs:generate` (`docs/blocks/7-collaboration/channel.md`,
  `docs/blocks/7-collaboration/question.md`, `blocks/ports.json`, `ui/views`).

## Shared surfaces

`blocks/7-collaboration/channel.yaml` is in the scope of `story:posting-rules`,
`story:message-origin-checks` (both stopped by `ess-blocker:caller-in-related-guard`) and
`story:governance-types` (gaps 5 and 7, `PostMessage`, `TakePost`, `SendMessage`). This story adds
to `Subscription`, `Subscribe` and new rows, and changes none of their commands; no edge,
whichever lands second rebases.

`blocks/7-collaboration/question.yaml` is in the scope of `story:governance-types` (its gap 6, the
only one on `Ask`, moved to `story:decision-kinds`, implemented) and `story:posting-rules`
(`AnswerOption.binds` gains `channel_id`; stopped). This story adds a field to `Question`, an input
to `Ask` and a field to `QuestionAsked` and `Questions`, and reads none of theirs; no edge,
whichever lands second rebases.

## Not in this story

- A view field `online` (`ess-blocker:guard-arithmetic`): it compares `now` with
  `last_beat_at` plus `online_for_seconds`, a stored time plus a stored integer, which no ESS view
  or guard states (ESS-VIEW-001 for a computed field; the filter does not parse). A reader computes
  it from the two stored fields.
- A `QuestionId` on `ControlAct` (rule 5, above); the question names the act instead. The answer a
  click gave to a question is the question's own record.
- Checking that the task, run or decision exists, that a question's `control_act_id` names a
  recorded act, or that the clicking party may see the post: the ids are recorded as the runtime
  states them.
- `StartRun` or another work or authority command naming a post.

## Acceptance

ESS checks a scenario's views once, after its whole timeline. A step item below is that step's
outcome, error or event; a view item holds at the end of its scenario. Step 1 of each
`online-window-*` scenario, on 2026-12-01 from 09:00:00Z, actor `Participant`, caller party
`00000000-0000-4000-8000-0000000016a1` (`Principal`): `OpenSharedChannel` kind `AgentMessage`,
distribution `Topic`, ordered true, may_lose false (channel Q, captured).

1. Scenario `online-window-stored` (2 `Subscribe` to Q, party `...16a1`, online_for_seconds 120,
   captured S; 3 `Beat` S by `...16a1`), step 2: outcome `subscribed`.
2. Same scenario, step 2: event `Subscribed` with `online_for_seconds: 120`.
3. Same scenario, step 3: outcome `beat`.
4. At the end of `online-window-stored`: the `Subscriptions` row of S has
   `online_for_seconds: 120`.
5. At the end of `online-window-stored`: the `Subscriptions` view, which holds that one
   subscription, satisfies `defined(last_beat_at)`.
6. Scenario `online-window-refused` (2 `Subscribe` to Q, party `...16a1`, online_for_seconds 0),
   step 2: refused `OnlineWindowNotPositive`.
7. Same scenario, step 2: no `Subscribed` event.
8. Scenario `online-window-absent` (2 `Subscribe` to Q, party `...16a1`, no online_for_seconds),
   step 2: outcome `subscribed`.
9. At the end of `online-window-absent`: the `Subscriptions` view, which holds that one
   subscription, satisfies `not defined(online_for_seconds)`.
10. Scenario `click-joins-run`: steps 1-8 are steps 1-8 of
    `blocks/scenarios/work/one-open-run.yaml` (on 2026-11-29 from 10:00:00Z: a principal, an
    agent, a revision, a process, `CreateTask` captured T, an assignment offered and activated,
    `StartRun` captured R). Then, actor `Participant`, caller party `...16a1`: 9
    `OpenSharedChannel` kind `AgentMessage`, distribution `Queue`, ordered true, may_lose false
    (channel Q); 10 `Subscribe` to Q, party `...16a1`; 11 `PostMessage` on Q from `...16a1`, act
    `Request`, content `{digest: sha256-retry-page, length: 200, class: control}` (post P,
    captured); 12 `RecordControlAct` post P, party `...16a1`, run_id R, task_id T; 13
    `RecordControlAct` post P, party `...16a1`, decision_id
    `00000000-0000-4000-8000-0000000016d1`; 14 `RecordControlAct` post P, party `...16a1`, no
    task, run or decision; 15 `RecordControlAct` post
    `00000000-0000-4000-8000-0000000016ff`, never posted, party `...16a1`, run_id R; 16
    `RecordControlAct` post P, party `00000000-0000-4000-8000-0000000016a2`, run_id R; 17
    `RecordControlAct` post P, party `...16a1`, asked_question true, no task, run or decision (act
    A, captured from `ControlActRecorded`); 18, actor `Asker`, caller party `...16a1`: `Ask`
    addressee `...16a2`, kind `Choice`, text `{digest: sha256-which-fix, length: 120, class:
    question}`, options `{letter: A, label: retry, meaning: Choice}` and `{letter: B, label: skip,
    meaning: Choice}`, no default and no deadline, control_act_id A. Step 12: outcome `recorded`.
11. Same scenario, step 12: event `ControlActRecorded` with `run_id` R.
12. Same scenario, step 13: outcome `recorded`.
13. Same scenario, step 14: refused `ControlActProducedNothing`.
14. Same scenario, step 15: refused `UnknownPost`.
15. Same scenario, step 16, a party other than the caller: refused `NotTheCaller`.
16. Same scenario, step 17, an act that only asked a question: outcome `recorded`.
17. Same scenario, step 18: outcome `asked`.
18. Same scenario, step 18: event `QuestionAsked` with `control_act_id` A.
19. At the end of `click-joins-run`: the `ControlActs` view contains a row with `post_id` P and
    `run_id` R.
20. At the end of `click-joins-run`: the `ControlActs` view contains a row with `post_id` P and
    `task_id` T.
21. At the end of `click-joins-run`: the `ControlActs` view contains a row with `post_id` P and
    `decision_id: 00000000-0000-4000-8000-0000000016d1`.
22. At the end of `click-joins-run`: the `ControlActs` view contains a row with
    `control_act_id` A and `asked_question: true`.
23. At the end of `click-joins-run`: the `Questions` view contains a row with `control_act_id` A.
24. `task check:blocks`, `task check:ports` and `task check:generated` pass (it runs `ess specify validate --path blocks --strict-requires` and
    `task check:layers`), with the existing channel and question scenarios unchanged.
25. The test step: no test over 60 s, the step within 120 s.

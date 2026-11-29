---
format: aep.planning-md/3
id: story:trigger-reactions
kind: story
status: implemented
title: 'Trigger reactions: Wake or Command, a typed condition, one firing per subject'
summary: Trigger gets reaction kind Wake or Command with intake as a field mapping and the condition as a guard predicate over the event's fields (G15).
relations:
- decomposes: epic:events-and-storage
- depends_on: story:event-channel
scope:
- confidence: inferred
  path: CHANGELOG.md
- confidence: cited
  path: blocks/7-collaboration/trigger.yaml
- confidence: inferred
  path: blocks/scenarios/trigger
- confidence: inferred
  path: docs/blocks/7-collaboration/trigger.md
- confidence: inferred
  path: website/src/generated
revision: 9
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T20:37:01Z", actor: "human:operator", revision: 7, decided_on: {"recorded":{"test_result":1}}}
- {from: "proposed", to: "active", at: "2026-11-29T20:37:01Z", actor: "human:operator", revision: 8, decided_on: {"recorded":{"test_result":1}}}
- {from: "active", to: "implemented", at: "2026-11-29T20:37:01Z", actor: "human:operator", revision: 9, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

A trigger reacts to an event with more than waking an agent. `Trigger` gets a reaction kind:
`Wake` (today's behaviour; `agent_revision_id` becomes optional for other kinds) or `Command` (a
named command of the blocks as text, with `intake` as the mapping from the event's fields to the
command's input). The condition is a predicate over the event's fields only, in the guard predicate
form the blocks already use (`all`, `any`, comparisons, `defined`). A second firing for one
`subject_key` is another firing of the same subject, answered by the trigger's subject policy
(owner decision, 2026-11-29); the only duplicate guard is the event's own `firing_id`. Design:
`design/events-and-storage.md` E2, P2 A, P3 A. Epic: `epic:events-and-storage`.

## Scope

- `blocks/7-collaboration/trigger.yaml`: the reaction kind, the condition and `intake` typed, the
  `UNMAPPED:` markers of G15 for condition and intake removed.
- `blocks/scenarios/trigger/`: scenarios for a `Command` reaction and a condition that does not
  hold.
- Generated: `docs/blocks/7-collaboration/trigger.md`, `website/src/generated/`.
- `CHANGELOG.md`.
- Time synthesis before and after; builds and tests through `slot`; no test over 60 s, the test
  step within 120 s, a pool job over 10 minutes is killed.

## Acceptance

- Given an authored scenario with an `OnEvent` trigger of reaction kind `Command` on
  `agentic.work.DeliverableAccepted` and no `agent_revision_id`, when `task check:blocks` runs, the
  trigger is defined and its firing names the command.
- Given an authored scenario that defines a `Wake` trigger without `agent_revision_id`, when
  `task check:blocks` runs, the definition is refused.
- Given `blocks/7-collaboration/trigger.yaml`, when
  `grep -c 'consumer gap G15' blocks/7-collaboration/trigger.yaml` runs, it prints 0 after this
  story (condition and intake; the duplicate part was closed by story trigger-subject-key).
- Given the test step, when it runs, no test runs over 60 s and the step ends within 120 s.

## Not in this story

Firing reactions in the simulator (`story:sim-store-and-bus`); a query language beyond the guard
form (P3).

## Delivered

In batch 14 (integration/2026-11-29-h, PR #62, merge d519333). ReactionKind Wake or Command; the condition is typed (all/any comparisons over event fields), and so is intake (command input from an event field); ReactionTargetMissing; scenarios command-reaction and reaction-target-missing. Consumer gap G15 closed. Dropped from scope: a scenario for a condition that does not hold. The scheduler evaluates the condition before FireTrigger, so no firing exists to observe; the FireTrigger comment states the rule.

---
format: aep.planning-md/3
id: story:trigger-subject-key
kind: story
status: implemented
title: An equal subject_key is the same subject, answered by the subject policy
relations:
- decomposes: epic:events-and-storage
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T15:38:38Z", actor: "human:operator", revision: 2, decided_on: {"recorded":{"test_result":1}}}
- {from: "proposed", to: "active", at: "2026-11-29T15:38:38Z", actor: "human:operator", revision: 3, decided_on: {"recorded":{"test_result":1}}}
- {from: "active", to: "implemented", at: "2026-11-29T15:38:38Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

An equal `subject_key` on a trigger firing means the same subject, and the trigger's subject
policy decides what happens (owner decision D62 = B, 2026-11-29). Today one key serves both the
duplicate check and the subject policy (`blocks/7-collaboration/trigger.yaml`, the note moved to a
YAML comment beside `subject_key` in batch 12).

## Scope

- `blocks/7-collaboration/trigger.yaml`: `FireTrigger` no longer refuses an equal key as a
  duplicate; the subject policy (`agentic.trigger.SubjectPolicy`: its variants, e.g. Replace and the
  others it has) answers a firing whose subject already has an open firing. If a separate
  duplicate guard is still needed (the same event delivered twice), it uses the event's own
  identity, not the subject key; say which in the block and the report.
- Authored scenarios: two firings with one subject under each policy variant; a redelivered event.
- Remove the comment that names the open question. `sim check` parity where the simulator fires
  triggers; the KPI catalogue's counts of firings stay correct.

## Acceptance

- Each scenario fails first, passes after; `slot --timeout 30m task check` green.
- Breaking change written in CHANGELOG.

## Not in scope

Trigger reactions (story:trigger-reactions).

## Delivered

In batch 13 (integration/2026-11-29-g, PR #58, merge bcff948673b805957f2ef502748cfe97a7a0e25f). firing_id stays the only duplicate guard (owner decision D62 = B).

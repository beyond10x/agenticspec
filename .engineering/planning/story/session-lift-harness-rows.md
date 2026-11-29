---
format: aep.planning-md/3
id: story:session-lift-harness-rows
kind: story
status: proposed
title: The session lift writes harness session, turn and tool call rows
relations:
- decomposes: epic:evaluation-loop
- informed_by: story:session-lift
- informed_by: story:agent-run-lift
scope:
- confidence: cited
  path: crates/agenticspec-records/src
- confidence: cited
  path: crates/agenticspec-records/tests
revision: 3
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T23:00:42Z", actor: "human:operator", revision: 2}
---
## Problem

R154 (adopter's R19, G16): an adopter modelling an operations setup, read against main 658f9d7. An
observed session lifted from a transcript should land as `HarnessSession`, `Turn` and `ToolCall`
rows joined to the lifted `Run`. Example: one observed session with two turns and three tool calls.
The lift writes no such rows (`crates/agenticspec-records/src/blocks.rs`).

`story:session-lift` lifts a session into `Task`, `Run`, `Step`, `Question` and `Message` rows;
`story:agent-run-lift` (draft) lifts a runtime's run records into harness events. This story adds
the harness rows to the session lift.

## Outcome

The session lift writes `agentic.harness` `HarnessSession`, `Turn` and `ToolCall` rows, each with
the IR node it came from, and the lifted `Run.harness_session_id` names a written row.

## Acceptance

- Lifting the example writes 1 session, 2 turns and 3 calls, and the run's session id resolves to
  the written session.
- Two lifts of the same transcript write the same bytes.
- Builds and tests through `slot`; no test over 60 s, the test step within 120 s, a pool job over
  10 minutes is killed.

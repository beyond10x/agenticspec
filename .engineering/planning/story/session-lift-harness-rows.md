---
format: aep.planning-md/3
id: story:session-lift-harness-rows
kind: story
status: implemented
title: The session lift writes harness session, turn and tool call rows
relations:
- decomposes: epic:evaluation-loop
- informed_by: story:session-lift
- informed_by: story:agent-run-lift
scope:
- confidence: cited
  path: CHANGELOG.md
- confidence: cited
  path: crates/agenticspec-records/src/blocks.rs
- confidence: cited
  path: crates/agenticspec-records/tests/fixtures/blocks/call-states.jsonl
- confidence: cited
  path: crates/agenticspec-records/tests/lift/mod.rs
- confidence: cited
  path: crates/agenticspec/tests/blocks/mod.rs
- confidence: cited
  path: docs/queries.md
- confidence: cited
  path: queries/blocks.sq
revision: 11
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T23:00:42Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-30T11:04:58Z", actor: "human:operator", revision: 10}
- {from: "active", to: "implemented", at: "2026-11-30T14:19:43Z", actor: "human:operator", revision: 11, decided_on: {"recorded":{"test_result":1}}}
---
## Problem

R154 (adopter's R19, G16): an adopter modelling an operations setup, read against main 658f9d7.
An observed session lifted from a transcript should land as `agentic.harness` `HarnessSession`,
`Turn` and `ToolCall` rows joined to the lifted rows. Example: one observed session with two turns
and one tool call.

What is already there, not repeated here:

- `agenticspec blocks lift` writes `Task`, `Assignment`, `Run`, `Question`, `Message` and `Step`
  rows (`story:session-lift`; `crates/agenticspec-records/src/blocks.rs:24-31`, rules
  `queries/blocks.sq`).
- The lifted rows already name harness rows by derived identifiers that resolve to nothing:
  `Run.harness_session_id` and `Step.harness_session_id` are `uid("session", "<session>/<agent>")`
  (`blocks.rs:169`, `:226`, `:256`), a sent `Message.sent_by_call` is
  `uid("call", "<session>/<call id>")` (`blocks.rs:330-331`) and a read `Message.received_in_turn`
  is `uid("turn", <turn node>)` (`blocks.rs:340`).
- The fact base holds what the rows need: `agent` (`id, session, parent, role, depth, spawned_by,
  started_at, ended_at`), `turn` (`node, agent, model, ctx, uncached, cache_read, write_5m,
  write_1h, output`), `call`, `decided` and `completed`
  (`crates/agenticspec-records/src/sq/facts.rs:119-185`).
- The block entities exist: `agentic.harness.HarnessSession`, `Turn` and `ToolCall`
  (`blocks/4-agent/harness.yaml:181`, `:329`, `:396`). Batches o to q changed none of the fields
  this lift writes (`name` moved to `NameSession`; it is optional and stays unwritten).

`story:agent-run-lift` (draft) lifts a runtime's run records into harness events; this story adds
harness rows to the lift of a transcript.

## Outcome

`blocks lift` also writes, with the identifiers above, so every one of them resolves to a written
row:

- one `agentic.harness.HarnessSession` per agent of role `Main` or `SubAgent`, id
  `uid("session", "<session>/<agent>")`: `role`, `depth`, `opened_at` (the agent's `started_at`),
  `parent_session_id` for a sub-agent (its parent's session id); state `Ended` when the agent has
  `ended_at`, else `Open`; `not_recorded: [harness_id, agent_revision_id, principal_id, max_depth,
  context_window, permission_mode]`; evidence: the agent's first node;
- one `agentic.harness.Turn` per `turn` node of such an agent, id `uid("turn", <node>)`:
  `harness_session_id`, `usage` (`input_tokens` = `uncached`, `cache_read_tokens` = `cache_read`,
  `cache_write_tokens` = `write_5m + write_1h`, `output_tokens` = `output`), `context_tokens` =
  `ctx`, `at`; state `Recorded`; `not_recorded: [inference_id]`;
- one `agentic.harness.ToolCall` per `call` node of such an agent, id
  `uid("call", "<session>/<call id>")`: `harness_session_id`, `input` (`class: tool_input`);
  `verdict` and `decider` when `decided` records them, `output` (`class: tool_output`) when
  `completed` does; state `Denied` when `decided` records `Refuse` (verdict `Deny`, no output),
  `Completed` or `Failed` (by `ok`) when `completed` records the result, and `Requested` (no
  verdict, no decider, no output) when neither records the call; `not_recorded: [tool_id]`.

New rules `block_session`, `block_turn` and `block_call` in `queries/blocks.sq`, their `?-`
queries appended after the seven there (`queries/blocks.sq:77-83`), so the index of every existing
query stays. The three entities join `ENTITIES` (`blocks.rs:24-31`), which orders a node's rows and
lists the counts `blocks lift` prints.

## Scope

- `queries/blocks.sq`: the three rules and queries.
- `crates/agenticspec-records/src/blocks.rs`: `ENTITIES` and the three row kinds in `lift`.
- `crates/agenticspec-records/tests/lift/mod.rs`: the tests below.
- `crates/agenticspec-records/tests/fixtures/blocks/call-states.jsonl` (new): the fixture of a
  refused call and a call without a result.
- `crates/agenticspec/tests/blocks/mod.rs`: the counts `blocks lift` prints.
- `docs/queries.md`: the rules table (lines 135-143) and the paragraph under it.
- `CHANGELOG.md`: one line under Added.

## Shared surfaces

`story:agent-run-lift` (draft) has `crates/agenticspec-records/src` and `tests` in its scope; it
should write its harness rows with the identifiers this story fixes. Both write `HarnessSession`,
`Turn` and `ToolCall` rows in `blocks.rs`, so `story:agent-run-lift` depends on this story (edge
recorded). `CHANGELOG.md` is shared
with most open stories; a merge appends a line.

## Not in this story

- `agentic.model.Inference` rows: `Turn.inference_id` stays `not_recorded`. An `Inference` needs
  `route_id` and `request` (`blocks/2-intelligence/model.yaml:218-222`); a transcript records
  neither, only the model name and the usage. No story is planned for a transcript;
  `story:agent-run-lift` lifts inference events from a runtime's run records, which name them.
- `agentic.tool.Tool` rows: `ToolCall.tool_id` stays `not_recorded`; the tool's name stays the
  `action` of its `Step` row. A `Tool` needs `tool_provider_id`, `input_contract` and
  `output_contract` (`blocks/3-capability/tool.yaml:46-62`); a transcript records
  only the tool's name and category. No story is planned: no source the lift reads holds a
  tool's provider or contracts.
- `agentic.harness.Compaction` rows from `compacted`. A `Compaction` needs `tokens_after`; the
  fact base records only the size before (`compacted(node, agent, before)`,
  `crates/agenticspec-records/src/sq/facts.rs:187`). No story is planned; reading the size after
  from the next turn's context would be an inference, not a record.
- Agents of role `SideCall`: no session, turn or call row. `agentic.harness.SessionRole` is
  `Main` or `SubAgent` (`blocks/4-agent/harness.yaml:70-72`); a side call is a model call of the
  harness outside every agent's conversation, so the block has no session for it. No story is
  planned; it would start with a change of the harness block.
- `ToolCall` rows in state `Allowed` (decided, no result). A transcript records a call's decision
  and its result in one tool result: the lift pushes a `CompleteToolCall` with every accepted
  `DecideToolCall` (`crates/agenticspec-records/src/claude.rs:867-892`), so an accepted call of a
  transcript is always `Completed` or `Failed` and no fixture can hold an `Allowed` one. Home:
  `story:agent-run-lift` (draft), which lifts tool call events from a runtime's run records, the
  one source that could record a decision apart from its result.
- Run records of a runtime (`story:agent-run-lift`).
- Nothing here is stated in ESS: the lift is Rust over sq rules, so no ESS blocker applies.

## Acceptance

Fixtures under `crates/agenticspec-records/tests/fixtures/blocks/`: `lift-demo` (main agent:
assistant messages `m1`-`m5`, calls `t1` `Agent`, `t2` `AskUserQuestion`, `t3` `SendMessage`;
sub-agent `b1`: messages `sm1`, `sm2`, call `u1` `Grep`), `peer-message` (messages `p1`, `p2`,
call `x1` `Bash`) and `call-states` (new, `call-states.jsonl`, four records: a human prompt; one
assistant message `c1` with calls `y1` `Bash` and `y2` `Read`; one tool result for `y1` only,
`is_error: true`, with `permissionDecision: {decision: reject, source: hook, reasonType: hook}`,
the form of `crates/agenticspec/tests/fixtures/project/s1.jsonl:6`; then a closing assistant
message `c2`; `y2` gets no result).

1. `agenticspec blocks lift <fixtures>/lift-demo.jsonl` prints in `entities`
   `agentic.harness.HarnessSession` rows 2, `agentic.harness.Turn` rows 7 and
   `agentic.harness.ToolCall` rows 4 (test `lift_prints_the_rows_and_what_is_not_observable`,
   `crates/agenticspec/tests/blocks/mod.rs:39`).
2. Lifting `peer-message` writes 1 `HarnessSession`, 2 `Turn` and 1 `ToolCall` rows (new test in
   `tests/lift/mod.rs`).
3. In `lift-demo`, the `harness_session_id` of every `Run` and `Step` row equals the `id` of a
   written `HarnessSession` row (new test).
4. In `lift-demo`, the session row of `b1` has `role: SubAgent`, `depth: 1` and
   `parent_session_id` equal to the id of the main agent's session row (new test).
5. In `lift-demo`, the `Sent` `Message` row's `sent_by_call` equals the id of the `ToolCall` row
   whose evidence is the node of call `t3`, and that row has state `Completed` (new test).
6. In `lift-demo`, the `Turn` row of message `m1` has `usage` `{input_tokens: 3,
   cache_read_tokens: 0, cache_write_tokens: 20000, output_tokens: 30}` (`ephemeral_5m` 0 +
   `ephemeral_1h` 20000), `context_tokens` 20003 (3 + 0 + 20000, `usage_of`,
   `crates/agenticspec-records/src/claude.rs:610-633`), `at` `2026-11-25T09:00:05.000Z` and
   `harness_session_id` the id of the main agent's session row (new test).
7. In `lift-demo`, the session row of `b1` has state `Ended`: the fact base writes `ended_at`
   for every agent, the time of its last node (`crates/agenticspec-records/src/sq/facts.rs:655`),
   so every lifted session is `Ended` and none is `Open` (new test).
8. In `peer-message`, the `ToolCall` row of call `x1` (`Bash`; its result has `is_error: true`)
   has state `Failed`, `verdict` `Allow` (decided `Accept`), `decider` `NotRecorded` (the result
   carries no `permissionDecision`, `claude.rs:432-435`) and `output` `{class: tool_output,
   length: 6}` whose `digest` is the `completed` digest of `exit 1` (new test).
9. In `call-states`, the `ToolCall` row of call `y1` (refused by a hook) has state `Denied`,
   `verdict` `Deny`, `decider` `Hook` and no `output` (new test
   `a_refused_call_is_denied_and_a_call_without_a_result_is_requested` in `tests/lift/mod.rs`).
10. Same test: the `ToolCall` row of call `y2` (no result) has state `Requested` and no `verdict`,
    `decider` or `output`; `call-states` writes 1 `HarnessSession`, 2 `Turn` and 2 `ToolCall`
    rows, and no row of state `Allowed`.
11. In `peer-message`, the first `Message` row's `received_in_turn` equals the id of a written `Turn`
    row (test `a_received_message_names_the_turn_that_received_it`, `tests/lift/mod.rs:173`).
12. Every row of the three fixtures, the new ones included, passes `rows::check_row` with no
    problem (test `every_lifted_row_is_declared_by_the_blocks`, `tests/lift/mod.rs:104`, its
    fixture list extended by `call-states`), and a scenario whose `given` is the lifted rows of
    `lift-demo` passes the scenario check (test
    `a_scenario_whose_given_is_the_lifted_rows_passes_the_check`, `:120`).
13. Two lifts of each of the three fixtures write the same bytes (test
    `two_lifts_of_one_session_write_the_same_bytes`, `:155`, its fixture list extended by
    `call-states`).
14. `agenticspec blocks scenario` writes the same draft for `lift-demo` as before: the new rows add
    no event (tests `two_drafts_of_one_session_write_the_same_bytes` and
    `scenario_writes_a_draft_the_simulator_accepts`, unchanged).
15. `agenticspec query queries/blocks.sq --transcript <fixtures>/lift-demo.jsonl`: query 0 is still
    `block_task` with 1 row and query 1 `block_run` with 2 (test
    `the_rules_show_the_rows_as_a_query_module`).
16. `docs/queries.md` lists `block_session`, `block_turn` and `block_call` with their entities.
17. `task check` passes for the steps `test` and `check:rust`.
18. The test step: no test over 60 s, the step within 120 s.

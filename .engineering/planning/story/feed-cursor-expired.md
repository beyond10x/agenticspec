---
format: aep.planning-md/3
id: story:feed-cursor-expired
kind: story
status: implemented
title: A feed resumed after an expired cursor is answered 410 (R126)
relations:
- decomposes: epic:view-layer
- informed_by: story:interface-ports
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T22:23:46Z", actor: "human:operator", revision: 2, decided_on: {"recorded":{"test_result":1}}}
- {from: "proposed", to: "active", at: "2026-11-28T22:23:46Z", actor: "human:operator", revision: 3, decided_on: {"recorded":{"test_result":1}}}
- {from: "active", to: "implemented", at: "2026-11-28T22:23:46Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

The feed of the runtime UI interface (R2) says when a cursor expired (R126, the wire half). A
reconnect with `Last-Event-ID: c`, where the source no longer holds the events after `c`, answers
status 410 with `{"error": "cursor_expired", "cursor": "<c>"}` and no event, never a stream that
silently skips; the client then rereads state through R1. This is the answer `CursorExpired` of
the protocol of `architecture.feed` (`story:interface-ports`). The fixture source can play it, and
`agenticspec ui conform` checks it. No ESS change: the channel block's own `CursorExpired` stays
with `story:event-channel`.

## Scope

- `ui/runtime.openapi.yaml:111-131` (cited): the 410 response of `subscribe`, the schema
  `CursorExpired`, and the R2 paragraph of the description.
- `crates/agenticspec-ui/src/source.rs` (cited: the R2 route near `:524`): a channel script may
  name the first cursor it still holds (inferred: a `retained_from` key of the script, or a fixture
  source setting); a resume before it answers 410.
- `crates/agenticspec-ui/src/serve.rs` (inferred): `ui serve` answers the same when its fixtures
  name a retention.
- `crates/agenticspec-ui/src/conform.rs:748` (cited, `R2 resume`) and `judge_resume` `:1043`
  (cited): a check `R2 expired at <scope>` when the plan names an expired cursor: 410 with the
  body passes; any event at or after the cursor fails. A `Faults` entry that streams instead.
- `crates/agenticspec-ui/tests/` (inferred: the module that tests the fixture source and
  conformance).
- `ui/README.md` (cited: the wire for a host), `CHANGELOG.md`.

## Acceptance

- Given a fixture channel that holds events from cursor 4 on, when a client reconnects with
  `Last-Event-ID` 2, the answer is 410 with `{"error": "cursor_expired", "cursor": "2"}` and no
  `event:` line. Failing first: that test against the fixture source.
- Given the same channel and `Last-Event-ID` 4, the client receives exactly the events after 4,
  as before.
- Given a source with the fault that streams after an expired cursor, when `ui conform` runs with
  the expired cursor in its plan, the check `R2 expired` fails and names the channel and cursor.
- Given a source that answers 410 correctly, the check passes; with no expired cursor in the plan,
  the check is skipped, not failed.
- Given the test step, no test runs over 60 s and the step ends within 120 s; one fixture source
  per test run.

## Not in scope

Retention in `agenticspec serve` (the sessions UI server keeps every event); `CursorExpired` in
the channel block; the generated client's reaction beyond rereading through R1.

## Delivered

In batch 8 (integration/2026-11-28-f, PR #49, merge 033f7f9).

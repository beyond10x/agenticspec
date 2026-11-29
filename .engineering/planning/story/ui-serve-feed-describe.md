---
format: aep.planning-md/3
id: story:ui-serve-feed-describe
kind: story
status: implemented
title: ui serve answers an expired cursor with 410 and R6 describe
relations:
- decomposes: epic:view-layer
- informed_by: story:source-description
- informed_by: story:feed-cursor-expired
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T00:44:21Z", actor: "human:operator", revision: 2, decided_on: {"recorded":{"test_result":1}}}
- {from: "proposed", to: "active", at: "2026-11-29T00:44:21Z", actor: "human:operator", revision: 3, decided_on: {"recorded":{"test_result":1}}}
- {from: "active", to: "implemented", at: "2026-11-29T00:44:21Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

`agenticspec ui serve` (the fixture server of the runtime UI interface) answers the two operations
batch 8 added to the interface, so a client or a conformance run against it sees them: a feed
resumed after a cursor it no longer holds gets 410 `{"error":"cursor_expired","cursor":"<c>"}` and no
event (R126), and `GET /api/describe` answers R6 (R127) as the fixture source does.

## Scope

- `crates/agenticspec-ui/src/serve.rs` (and `source.rs`, `interface.rs`, `wire.rs` helpers added in
  batch 8, commit d2b352d), `crates/agenticspec/src/serve.rs` if the CLI serves it.
- The fixture data `ui serve` reads (`ui/views/serve.fixtures.json` or the like): a retention per
  channel and the `describe` section, as `source.json` got in batch 8.
- Batch 8 noted: a level channel joins several scripts into one cursor, so retention per script has
  no clear meaning there; define retention per channel as served (the oldest cursor the channel
  still holds) and document it in `ui/README.md`.
- `ui conform` plan-free mode (`run_plane`): add the `R6` check and, where the served source states
  its retention, the `R2 expired` check, so `ui conform` against `ui serve` covers both.

## Acceptance

- Failing first: a test starts `ui serve` on fixtures (as the existing serve tests do), asks
  `/api/describe` and gets the description of the fixture architecture; reconnects a feed with a
  cursor older than the channel holds and gets 410 and no event. Red on main (404 / 200).
- `ui conform` against `ui serve` passes and counts R6 and R2 expired as checked, not skipped.
- `task check` green.

## Not in scope

The generated client's handling of 410; a UI page showing the description.

## Delivered

In batch 9 (integration/2026-11-29-c, PR #51, merge 0e5f242).

---
format: aep.planning-md/3
id: story:sim-replay-page
kind: story
status: draft
title: The sim run page replays its event log over the graph
summary: Play, pause, speed, scrub, seed and variant; per-part queue, busy and spend; links mark items they carry.
relations:
- decomposes: epic:simulator-and-search
- depends_on: story:sim-event-log
revision: 1
---
## Outcome

The page `agenticspec sim run --events` writes (`index.html` beside `result.json` and
`events.jsonl`) plays the run's event log back over the architecture graph. Today the page holds
the graph, the KPIs per part and a static timeline SVG; nothing moves. An adopter asked for this on
2026-11-30 to watch a simulation; one of its runs has 94,473 events.

## Scope

- `crates/agenticspec-render/src/page.rs`, `src/architecture/`: the replay controls and the
  per-part counters on the page.
- `crates/agenticspec-sim/src/cli.rs` (`run`), `src/event_log.rs`: what the page reads of
  `events.jsonl` (time, part path, block event, subject key, the link an item crosses).
- `ux/work/sim-page.json`: the page's work-count baseline; a Playwright spec beside the other
  page specs.
- Tests, `CHANGELOG.md`, the docs page of `sim run`.
- Builds and tests through `slot`; no test over 60 s, the test step within 120 s, a pool job over
  10 minutes is killed.

## Acceptance

1. Given `sim run <experiment> --events --out <dir>`, when `<dir>/index.html` is opened, it has
   play, pause, a speed choice, a scrubber over simulated time, and a choice of seed and variant
   for every run the result holds an event log of.
2. Given the page playing, each part of the graph shows its queue length, busy count and spend at
   the current simulated time, and these equal the values the event log gives at that time (a test
   reads the log and compares at 5 fixed times).
3. Given the page playing, a link is marked for the simulated interval in which an item crosses
   it, and only then.
4. Given a scrub to time t, the counters equal those of a play from 0 to t.
5. Given the 94,473-event run of the adopter's shape (a committed fixture or a generated one of the
   same count), the page loads and plays; its work counts (script bytes, requests, instructions
   where the host counts them) are held by `ux/work/sim-page.json` and a hang guard, per the
   browser-step rule of the beyond10x rules.
6. Given every committed experiment, each `result.json` is the same bytes as before.
7. Given the test step, no test runs over 60 s and the step ends within 120 s.

## Not in this story

Streaming events while `sim run` runs (`story:sim-live-stream`).

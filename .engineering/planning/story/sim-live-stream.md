---
format: aep.planning-md/3
id: story:sim-live-stream
kind: story
status: implemented
title: sim run streams its events to the replay page while it runs
summary: A --live run streams the baseline before the search and the shown run after it, with their replay records, through the ui serve feed; result.json unchanged.
relations:
- decomposes: epic:simulator-and-search
- depends_on: story:sim-replay-page
- depends_on: story:sim-event-log
revision: 7
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T02:41:04Z", actor: "human:operator", revision: 5}
- {from: "proposed", to: "active", at: "2026-11-30T02:41:04Z", actor: "human:operator", revision: 6}
- {from: "active", to: "implemented", at: "2026-11-30T06:10:55Z", actor: "human:operator", revision: 7, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

`agenticspec sim run --live` streams a run to the replay page while the simulator runs, so the
graph moves during the run. An adopter asked for this on 2026-11-30.

Which run: the shown run (the best variant) is known only after the whole search
(`search.rs`, `run_shown`), so it cannot stream as it simulates. `--live` streams the baseline at
the experiment's first seed (`Experiment::baseline_shown`) before the search starts, paced in
simulated time (`--pace <simulated seconds per second>`, default 60), then the shown run at the
same pace after the search. Each stream's events are numbered as `event_log` numbers them, from
`seq` 1.

Where: the feed of `ui serve` (the R2 operator feed in `crates/agenticspec-ui/src/serve.rs`: SSE on
127.0.0.1, `seq` cursors, `Last-Event-ID` resume) is reused. The change it needs: its replay source
(`Fixtures::replay`, a fixed `Vec<ReplayEvent>`) becomes appendable, so the simulator appends as it
goes. No second server.

What the page moves on: the feed carries, beside each event line, the `replay.json` records
(`agenticspec-sim-replay/1`: counter changes and link crossings) that the moment produced, built
by `replay_file.rs` of `story:sim-replay-page` one moment at a time from the recording hook it adds
in `sim.rs`. The live page reads the same records as the replay page, only as they arrive. This
story depends on `story:sim-replay-page` for that hook and that format.

## Scope

- `crates/agenticspec-ui/src/serve.rs`: an appendable replay source; an end marker.
- `crates/agenticspec-sim/src/replay.rs`, `src/event_log.rs`: build events one moment at a time
  with the same `seq` and subject keys as the post-hoc log.
- `crates/agenticspec-sim/src/cli.rs` (`run`), `crates/agenticspec/src/main.rs`: `--live`,
  `--pace`; print the address.
- `crates/agenticspec-sim/src/replay_file.rs`, `src/sim.rs`: emit the replay records of each
  moment as it is recorded, through the hook `story:sim-replay-page` adds.
- `crates/agenticspec-render/src/page.rs`: the page of `story:sim-replay-page` reads the feed.
- `spec/cli.yaml`, `spec/domains/cli.yaml`, `crates/agenticspec-cli-contract/`, tests,
  `CHANGELOG.md`, the docs page of `sim run`.
- Builds and tests through `slot`; no test over 60 s, the test step within 120 s, a pool job over
  10 minutes is killed.

## Acceptance

1. Given `sim run <experiment> --live`, it prints `agenticspec sim: live on http://127.0.0.1:<port>/`
   on stderr before the first event is streamed.
2. Given a test that holds the simulator after its first 10 events (a test hook on the appendable
   source) and connects, it receives those 10 events with `seq` 1 to 10, then the rest when
   released.
3. Given a finished live run, the events received for the baseline stream equal, line for line,
   the event log of `baseline_shown` written by `event_log`.
4. Given a finished live run, the events received for the shown stream equal, line for line, the
   `events.jsonl` that `--events` writes for the same experiment.
5. Given a client that connects after the run ended, it receives both streams from `seq` 1 and
   each stream's end marker.
6. Given both streams sent, the feed sends the end marker of each stream after its last event.
7. Given both end markers sent, the process exits 0 after the last client disconnects, or after
   `--linger <seconds>` (default 0) when no client is connected.
8. Given `--live`, every `result.json` is the same bytes as a run without it.
9. Given a finished live run, the replay records received for the shown stream equal that run's
   records in the `replay.json` that `--events` writes.
10. Given the page on the live address and the simulator held after its first N events (the hook
    of 2), each part's `data-` queue length, busy count and spend equal the received records'
    values at the time of event N, and no link carries `data-carrying` past that time.
11. Given the page on the live address, the scrubber's maximum is the time of the last received
    event.
12. Given the browser spec of the live page, its work counts are held by `ux/work/sim-page.json`
    beside the replay page's, with a hang guard.
13. Given the test step, it makes no network request outside 127.0.0.1.
14. Given the test step, no test runs over 60 s and the step ends within 120 s.

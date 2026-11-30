---
format: aep.planning-md/3
id: story:sim-replay-page
kind: story
status: implemented
title: The sim run page replays its event log over the graph
summary: Play, pause, speed, scrub, seed and variant; per-part queue, busy and spend; links mark items they carry.
relations:
- decomposes: epic:simulator-and-search
- depends_on: story:sim-event-log
revision: 5
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T02:40:48Z", actor: "human:operator", revision: 3}
- {from: "proposed", to: "active", at: "2026-11-30T02:40:48Z", actor: "human:operator", revision: 4}
- {from: "active", to: "implemented", at: "2026-11-30T06:10:54Z", actor: "human:operator", revision: 5, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

The page `agenticspec sim run --events` writes (`index.html` beside `result.json` and
`events.jsonl`) plays a run back over the architecture graph. Today the page holds the graph, the
KPIs per part and a static timeline SVG; nothing moves. An adopter asked for this on 2026-11-30 to
watch a simulation; one of its runs has 94,473 events.

The event log (`agenticspec-sim-events/1`) holds no queue length, busy count, spend or link, and
`ui serve --sim` and `story:sim-event-log` read its bytes. So the log stays as it is, and the
replay gets a file of its own: `replay.json` (`agenticspec-sim-replay/1`), written by the
simulator from the recorded run. Per run (variant and seed), it holds for each part the series of
changes of queue length, busy count and spend over simulated time, and each link crossing (from
part, to part, start, end, subject key). The page reads that file; it derives nothing from event
names.

Runs in `replay.json`: the baseline and the shown variant (the best, else the baseline), each at
every seed of the experiment. The shown variant at the first seed is the run `events.jsonl` holds.

## Scope

- `crates/agenticspec-sim/src/sim.rs`: record the cost of each step and each link crossing in the
  recorded run's timeline, behind the recording flag, so a run not recorded is unchanged.
- `crates/agenticspec-sim/src/replay_file.rs` (new): `replay.json` from recorded runs.
- `crates/agenticspec-sim/src/cli.rs` (`run`): with `--events`, also simulate the extra seeds and
  write `replay.json`.
- `crates/agenticspec-render/src/page.rs`, `src/architecture/`: the replay controls and the
  per-part counters; the page with no `replay.json` beside it stays as it is.
- `ux/work/sim-page.json` (new): the page's work counts; a Playwright spec beside the other page
  specs.
- `spec/cli.yaml`, `spec/domains/cli.yaml`, `crates/agenticspec-cli-contract/`, tests,
  `CHANGELOG.md`, the docs page of `sim run`.
- Builds and tests through `slot`; no test over 60 s, the test step within 120 s, a pool job over
  10 minutes is killed.

## Acceptance

1. Given every committed experiment run with and without `--events`, each `result.json` and each
   `events.jsonl` is the same bytes as at this story's base commit.
2. Given `sim run <experiment> --events --out <dir>` with 3 seeds and a best variant, `replay.json`
   holds 6 runs, and the run of the shown variant at the first seed has one crossing or counter
   change per line of `events.jsonl` that moves an item (a unit test lists the kinds).
3. Given a recorded run, the queue length and busy count of each part in `replay.json` at 5 fixed
   times equal the counts a test computes from the run's timeline at those times.
4. Given a recorded run, the spend of each part in `replay.json` at the run's end equals that
   part's `cost_usd` in `result.json`'s per-part KPIs of that run.
5. Given the page opened from `<dir>`, it has play, pause, a speed choice, a scrubber over
   simulated time, and a choice of variant and seed listing exactly the runs of `replay.json`.
6. Given the page scrubbed to time t, each part's displayed queue length, busy count and spend
   (read from `data-` attributes) equal `replay.json`'s values at t.
7. Given the page at time t, a link carries a `data-carrying` mark if and only if a crossing of it
   in `replay.json` spans t.
8. Given the page played from 0 to t, its counters equal those of a scrub to t.
9. Given the page opened from a directory without `replay.json`, it shows the graph, the per-part
   KPIs and the timeline as before, and no replay controls.
10. Given a fixture run of 94,473 events, the Playwright spec loads the page and reaches the run's
    end at the highest speed; its script bytes, requests and instructions are held by
    `ux/work/sim-page.json` (taken at the first green run, then ratcheted), and a hang guard
    fails the spec if the end is not reached.
11. Given the test step, no test runs over 60 s and the step ends within 120 s.

## Not in this story

Streaming a run while `sim run` runs (`story:sim-live-stream`).

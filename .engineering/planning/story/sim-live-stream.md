---
format: aep.planning-md/3
id: story:sim-live-stream
kind: story
status: draft
title: sim run streams its events to the replay page while it runs
summary: A --live run serves the replay page and streams the shown run's events in seq order; result.json unchanged.
relations:
- decomposes: epic:simulator-and-search
- depends_on: story:sim-replay-page
revision: 1
---
## Outcome

`agenticspec sim run` streams the events of the shown run to the replay page while it simulates,
so the graph moves during the run instead of after it. An adopter asked for this on 2026-11-30.

## Scope

- `crates/agenticspec-sim/src/cli.rs` (`run`), `src/sim.rs`: emit each event of the shown run as
  it happens, in the order and format of `events.jsonl`.
- `crates/agenticspec/src/serve.rs` or a `--live` flag of `sim run`: serve the page and the stream
  on a local port.
- `crates/agenticspec-render/src/page.rs`: the replay page of `story:sim-replay-page` reads the
  stream as well as the file.
- `spec/cli.yaml`, `spec/domains/cli.yaml`, `crates/agenticspec-cli-contract/`.
- Tests, `CHANGELOG.md`, the docs page of `sim run`.
- Builds and tests through `slot`; no test over 60 s, the test step within 120 s, a pool job over
  10 minutes is killed.

## Acceptance

1. Given `sim run <experiment> --live`, when a client connects to the printed address during the
   run, it receives the shown run's events in `seq` order, and the lines it received equal the
   `events.jsonl` the same run writes with `--events`.
2. Given a client that connects late, it receives every event from `seq` 0 before the live ones.
3. Given the page opened on the live address, it plays the events as they arrive with the
   controls of `story:sim-replay-page`; scrubbing reaches only times already received.
4. Given `--live`, every `result.json` is the same bytes as a run without it.
5. Given the browser step, the live page is held by work counts and a hang guard, per the
   browser-step rule of the beyond10x rules; the test step makes no network request outside
   localhost.
6. Given the test step, no test runs over 60 s and the step ends within 120 s.

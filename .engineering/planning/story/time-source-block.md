---
format: aep.planning-md/3
id: story:time-source-block
kind: story
status: proposed
title: A time source a runtime reads without starting runs
relations:
- decomposes: epic:building-blocks
scope:
- confidence: cited
  path: CHANGELOG.md
- confidence: cited
  path: blocks
- confidence: cited
  path: blocks/settings.yaml
- confidence: cited
  path: crates/agenticspec-sim/src
- confidence: cited
  path: crates/agenticspec-sim/tests
revision: 7
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T00:20:47Z", actor: "human:operator", revision: 2}
---
## Problem

R166 (an adopter modelling an operations setup, read against main 658f9d7): a runtime that needs the
current time can only get it over a trigger link to a clock, and the simulator then starts a run on
each tick: 86,400 runs a day for a clock of one second. There is no part a runtime reads without
being woken by it.

## Outcome

A time-source block: a part a runtime reads over a read link (not a trigger), giving the current
time of the run. The simulator starts no run from it; a run started by another trigger or input reads
the current simulated time from it. `sim check` accepts a read link to a time source and refuses a
trigger whose source is a time source with a hint to use a schedule trigger for timed starts.

## Acceptance

A test architecture where a runtime reads a time source and is woken by an `on_event` trigger: the
run count equals the number of events, not ticks; each run records the simulated time it read.
Every committed `result.json` keeps its bytes. Each test under 5 s; builds and tests through `slot`.

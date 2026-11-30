---
format: aep.planning-md/3
id: story:sim-bus-events
kind: story
status: implemented
title: The simulator delivers events over an event bus to on_event triggers
relations:
- decomposes: epic:events-and-storage
scope:
- confidence: cited
  path: CHANGELOG.md
- confidence: cited
  path: crates/agenticspec-sim/src/sim.rs
- confidence: cited
  path: crates/agenticspec-sim/src/sim/swarm.rs
- confidence: cited
  path: crates/agenticspec-sim/tests
revision: 8
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T22:53:00Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T22:53:00Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-30T06:10:51Z", actor: "human:operator", revision: 8, decided_on: {"recorded":{"test_result":1}}}
---
## Problem

R135 (an adopter designing an architecture on main 658f9d7): the simulator delivers no event over a
channel part of kind `event` (an event bus). An `on_event` trigger whose source is such a bus
never fires, so a reaction chain through a bus does not appear in the simulated numbers.
`story:sim-store-and-bus` (draft) plans delivery together with stores and `Command` reactions;
this story takes the delivery of events over a bus first.

## Outcome

An event a part emits onto a link to an event bus is delivered to every part with an `on_event`
trigger whose source is that bus, after the bus's delivery delay (default 0). The firing is in
the simulator's list of events. With no bus in an architecture, its `result.json` stays byte for
byte.

## Acceptance

A test architecture where part A emits onto bus B and part C has an `on_event` trigger on B: C
fires once per event A emits; every committed `result.json` is unchanged. Each test under 5 s;
builds and tests through `slot`.

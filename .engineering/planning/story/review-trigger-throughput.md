---
format: aep.planning-md/3
id: story:review-trigger-throughput
kind: story
status: proposed
title: A reviewer woken by on_message finishes as many tasks as one fed from the backlog
relations:
- decomposes: epic:simulator-and-search
- informed_by: story:architecture-references
scope:
- confidence: cited
  path: CHANGELOG.md
- confidence: cited
  path: crates/agenticspec-sim/src/sim.rs
- confidence: cited
  path: crates/agenticspec-sim/tests
revision: 5
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T23:22:43Z", actor: "human:operator", revision: 2}
---
## Problem

R163 (an adopter modelling an operations setup, read against main 658f9d7; its Q4, N10): an agent with a `review` link woken by an `on_message` trigger finishes
fewer tasks than the same agent fed from the backlog. Example: 4 workers and a verifier, 4 seeds:
73 tasks done fed from the backlog, 51 woken by the trigger; with `coordination: board` there is
no drop. A verifier variant nested as a module therefore scores low. The cause is not confirmed;
the adopter suspects that rework after a reject waits for the next firing.

## Outcome

The cause is found by a probe first (`aep:diagnosing`), then fixed: the two forms of the example
differ by at most their spread over seeds, or the difference is a stated property of the trigger
documented in the simulator's docs with the measured numbers.

## Acceptance

A test runs both forms of the example over 4 seeds and asserts the difference stays within the
seed spread (or the documented bound). Each test under 5 s.

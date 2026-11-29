---
format: aep.planning-md/3
id: story:test-step-budget
kind: story
status: implemented
title: The local test step keeps a margin under its bound
relations:
- decomposes: epic:simulator-and-search
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T00:44:21Z", actor: "human:operator", revision: 2, decided_on: {"recorded":{"test_result":1}}}
- {from: "proposed", to: "active", at: "2026-11-29T00:44:21Z", actor: "human:operator", revision: 3, decided_on: {"recorded":{"test_result":1}}}
- {from: "active", to: "implemented", at: "2026-11-29T00:44:21Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

The local test step keeps a margin under its 75 s bound: it ran 41-60 s in batch 8 gates (859-900
tests, 4 threads), 56 s and once over 75 s under load (one run killed at 660/877 tests while the
build host was loaded and blocks synthesis took 166 s). Find what the step spends and cut the
largest costs, without raising a timeout or adding shards.

## Scope

- Measure first: `cargo nextest run --workspace` timing per test (nextest's JUnit or
  `--final-status-level slow`), the ten slowest and the sum per binary, on the current main 340e013.
- Known slow: `agenticspec-docs check_fails_after_a_generated_file_is_edited_or_added` 5.6-9.4 s,
  `two_generations_are_the_same_bytes` 3-4.8 s, `best_of_*_tuning_reproduces_its_fitness` 2-4.3 s
  each, `the_workstation_trace_holds_every_invariant...` 3-6 s.
- Does anything in the test step run blocks synthesis or another expensive product per test, or
  start before tests while the step's clock runs? (The 166 s synthesis is a separate gate task;
  confirm whether it overlaps the test step's timed window.)
- Fix the largest costs by the rules of `~/beyond10x/AGENTS.md` § Tests stay fast (a product made
  once, a shared fixture keyed by digest under `target/`), and keep each test proving what it
  proved.

## Acceptance

- A report of before/after: the step's wall time on three runs each, the ten slowest before and
  after, under the same slot conditions.
- The slowest test under 3 s, or the reason it cannot be, named.
- `task check` green.

## Not in scope

The Playwright site step (its own budget), blocks synthesis time (ESS pin work).

## Delivered

In batch 9 (integration/2026-11-29-c, PR #51, merge 0e5f242).

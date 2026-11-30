---
format: aep.planning-md/3
id: story:spend-caps-run-agent
kind: story
status: implemented
title: Spend caps per run and per agent
relations:
- decomposes: epic:building-blocks
scope:
- confidence: cited
  path: blocks/4-agent/agent.yaml
- confidence: cited
  path: blocks/settings.yaml
- confidence: cited
  path: crates/agenticspec-sim/src
- confidence: cited
  path: crates/agenticspec-sim/tests
revision: 8
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T22:53:02Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-30T06:10:51Z", actor: "human:operator", revision: 7}
- {from: "active", to: "implemented", at: "2026-11-30T06:10:51Z", actor: "human:operator", revision: 8, decided_on: {"recorded":{"test_result":1}}}
---
## Problem

R132 (an adopter designing an architecture on main 658f9d7): spend caps exist only per calendar day
and month, on a runtime and on a budget (`blocks/settings.yaml`: `per_day_usd`, `per_month_usd`).
There is no cap per run or per agent, such as 150 USD a run or 3 USD an agent. The agent block's
limits carry `max_cost` (`blocks/4-agent/agent.yaml`), but no setting reaches it and the simulator
does not read it.

## Outcome

Settings `per_run_usd` on a runtime and a budget, and a per-agent cap set through the agent's
`max_cost`. The simulator ends a run that reaches its cap and counts it as stopped by the cap; the
blocks refuse a further call of a run or an agent over its cap.

## Acceptance

Tests: a run capped at a value below its cost stops at the cap and the result counts one capped
run; an authored scenario refuses a call of an agent over its `max_cost`. Every committed
`result.json` without the settings is unchanged.

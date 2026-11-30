---
format: aep.planning-md/3
id: story:presence-and-control-acts
kind: story
status: proposed
title: A presence window after the last heartbeat, and a control act joined to what it produced
relations:
- decomposes: epic:building-blocks
scope:
- confidence: cited
  path: blocks/7-collaboration/channel.yaml
- confidence: cited
  path: blocks/scenarios/channel
revision: 3
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T23:00:41Z", actor: "human:operator", revision: 2}
---
## Problem

R151 (adopter's R16, G9, G14): an adopter modelling an operations setup, read against main
658f9d7. "Online" is a stated window after the last heartbeat; a person's click on a control page
names the run, task, question or decision it produced. Example: heartbeat every 30 s, online for
120 s; a Retry click produces run R. Online is a reader's threshold
(`blocks/7-collaboration/channel.yaml:308`); no control act entity exists.

## Outcome

- `Subscription.online_for_seconds` and a view field `online`.
- Entity `ControlAct (post, task, run, question, decision)`, written by the command the click
  caused.

## Acceptance

- Scenario `presence-window`: a beat at t with `online_for_seconds` 120; read at t+100: online; at
  t+130: offline.
- Scenario `click-joins-run`: control post P, then `StartRun` naming P: a `ControlAct` row (P, R).
- `ess specify validate --path blocks --strict-requires` and `task check:blocks` pass.

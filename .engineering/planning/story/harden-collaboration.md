---
format: aep.planning-md/3
id: story:harden-collaboration
kind: story
status: implemented
title: Triggers, questions, channels and delegations follow the design and their ports
relations:
- decomposes: epic:building-blocks
revision: 5
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T05:11:59Z", actor: "human:operator", revision: 2, decided_on: {"recorded":{"test_result":1}}}
- {from: "proposed", to: "active", at: "2026-11-29T05:11:59Z", actor: "human:operator", revision: 3, decided_on: {"recorded":{"test_result":1}}}
- {from: "active", to: "implemented", at: "2026-11-29T05:11:59Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

Triggers, questions, channels and delegations follow the design, and their ports describe what a
consumer can do. Hardening pass 2 (design review, guard analysis, mutation audit). Owner decisions in force: AddIngress accepts a Part or a reserved implied audience (owner, 2026-11-29); a settings text that contradicts its block follows the block; a rule the design states and the block lacks becomes a named refusal. Each fix has a scenario that failed first.

## Scope (findings to close)

- `blocks/7-collaboration/trigger.yaml`: after DisableSchedule an OnSchedule trigger must not fire
  (take `fire-after-schedule-disabled.yaml`); choose the smallest rule: FireTrigger refuses while
  its schedule is not Enabled, or disabling the schedule disables its triggers.
- `blocks/7-collaboration/question.yaml`: Withdraw past the deadline is refused `deadline-passed` as
  Answer is (take `withdraw-after-deadline.yaml`).
- Ports (`crates/agenticspec-sim/src/contract/ports.rs` or the lifecycles): `trigger.schedule` names
  waiting state Schedule.Unchecked but AdvanceSchedule refuses anything not Enabled;
  `trigger.firing` intent_event TriggerFired while a queued firing emits FiringQueued;
  `principal.decide` requires Approve/Reject after every decision while Allow and Deny stay Recorded.
  Make each port's protocol one a consumer can follow.
- Scenarios for mutation survivors: `channel.yaml` CloseChannel shared-channel vs not-a-party;
  `delegation.yaml` DelegateOnward expiry-not-after-grant vs self-delegation;
  `10-evaluation/experiment.yaml` BestVariant order (two variants of different fitness and a tie).

## Acceptance

Each finding has a scenario or test that failed first and passes; the ports diff named; `task check`
green.

## Not in scope

authority.yaml (another story owns the decision's guards; this story only the port protocol).

## Delivered

In batch 10 (integration/2026-11-29-d, PR #53, merge 7e9c076). 


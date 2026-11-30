---
format: aep.planning-md/3
id: story:ess-pin-and-synthesis-time
kind: story
status: draft
title: Move the ess pin past 0.99.22 and measure block synthesis against the step budget
revision: 1
---
## Problem

Synthesizing the block suite after a change to `blocks/` runs far over the step budget (AGENTS.md
§ Tests stay fast: a step within 120 s). Measured in batch r on ess 0.99.22, one pool job each:

- R151: 462 s on the base, 506 s and 525 s with the change.
- R152: `check:blocks` and `check:fields` each spent about 11 minutes rebuilding their cached suite.
- R148: a synthesis of the base hit a 15-minute limit before printing a count.

The test step reads the cached suite and stays within budget (41-48 s); the cost is paid by every
change to `blocks/`, once per gate.

ess 0.99.23 says synthesis of a command with several row-set refusals no longer grows with each
one. ess 0.99.22's interpreter also leaves a Timestamp set with `generated: true` on an `updates`
outcome empty (`agentic.channel.Beat`, `last_beat_at`); the ess maintainers took it as a defect,
fixed in 0.99.25 or 0.99.26. R151's acceptance item 5 checks `Beat` by its event until then.

## Outcome

`ess-inputs.yaml` pins the first ess release with the `generated: true` fix. The synthesis time of
`check:blocks` on a cold cache is measured before and after the move, one pool job each, and
written in this story. Where it is still over 120 s, an issue on the ess repository names the
command and the time, and this story stays open on it.

## Acceptance

1. `ess specify toolchain which` in the repository prints the new release.
2. `blocks/scenarios/channel/online-window-stored.yaml` asserts `satisfies: defined(last_beat_at)`
   on the `Subscriptions` row after `Beat`, and `task check:blocks` passes.
3. The committed suites and generated files are regenerated with the new release, and
   `task check:generated`, `task check:ports` and `task check:fields` pass.
4. The cold-cache synthesis time of `task check:blocks` on 0.99.22 and on the new release are
   written in this story's body.
5. The test step: no test over 60 s, the step within 120 s.

## Scope

- `ess-inputs.yaml`, `blocks/ess-inputs.yaml`, `rust-toolchain.toml` (unchanged unless ess needs it)
- `blocks/scenarios/channel/online-window-stored.yaml`
- generated: committed suites and pages the new release changes.

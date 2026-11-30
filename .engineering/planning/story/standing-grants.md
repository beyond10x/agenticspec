---
format: aep.planning-md/3
id: story:standing-grants
kind: story
status: implemented
title: 'Standing grants: open-ended, a typed act, a typed condition and exclusions'
relations:
- decomposes: epic:building-blocks
- informed_by: story:governance-types
scope:
- confidence: cited
  path: blocks/0-foundation/shared.yaml
- confidence: cited
  path: blocks/6-governance/authority.yaml
- confidence: cited
  path: blocks/7-collaboration/trigger.yaml
- confidence: cited
  path: blocks/scenarios/authority
- confidence: cited
  path: blocks/settings.yaml
- confidence: cited
  path: crates/agenticspec-sim/src/settings.rs
- confidence: cited
  path: crates/agenticspec-sim/tests
revision: 8
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T23:00:36Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-30T04:41:21Z", actor: "human:operator", revision: 7}
- {from: "active", to: "implemented", at: "2026-11-30T06:37:19Z", actor: "human:operator", revision: 8, decided_on: {"recorded":{"test_result":1}}}
---
## Problem

R137 (adopter's R2, G2, G18): an adopter modelling an operations setup, read against main 658f9d7.
A standing rule such as "merge your own change requests without asking while the pipeline is
running, pending or succeeded, never in project group X, never a draft" cannot be written as a
grant a checker reads. Example: grant Allow, act Merge, scope `group-a/*`, condition `pipeline in
[running, pending, succeeded]`, excludes `[draft, review-requested, group-x/*]`, no end date.

- `expires_at` is required (`blocks/6-governance/authority.yaml:73`).
- `condition` has no grammar (`authority.yaml:89`, `:641`).
- The action class is a `ToolCategory` without commit, push, merge, tag or release
  (`blocks/0-foundation/shared.yaml:113-115`).
- The authority part's settings are `kind`, `action_class`, `scope`, `expires_after`
  (`blocks/settings.yaml:138-147`).

A Deny that applies whatever grant the caller names is `story:governance-types` gap 4
(prohibitions attach to a scope); this story takes the rest.

## Outcome

- `Grant.expires_at` becomes `Optional<Timestamp>`; absent means open-ended.
- A field `act` (enum `Commit, Push, Merge, Tag, Release, Post, Other`) beside `action_class`.
- `condition` on a grant, typed as the all/any condition the trigger block uses. `authority.yaml`
  is layer 6 and `trigger.yaml` layer 7, and a block may not read a higher layer
  (`scripts/check-layers.sh`), so `Condition`, `Comparison` and `ComparisonOp` move from
  `agentic.trigger` to `agentic.shared` (`blocks/0-foundation/shared.yaml`); `trigger.yaml` and the
  simulator's `condition` setting type read them there.
- `excludes`: a list of scopes and flags the grant does not cover; `grant-does-not-cover` refuses
  a request in an excluded scope.
- Authority part settings `act`, `condition`, `excludes` and `open_ended` (new in
  `blocks/settings.yaml`; none exists in `crates/agenticspec-sim/src/settings.rs` today), checked by
  `sim check` as the block checks them.

Not in this story: a Deny that applies whatever grant the caller names (`deny-dominates`); it is
`story:governance-types` gap 4 and its scenario moves there.

## Acceptance

1. Scenario `open-ended-grant`: `GrantAuthority` at T0 with no `expires_at` is `granted`; a
   `DecideRequest` naming it at T0 + 3650 days is not refused `grant-not-active`.
2. Scenario `grant-act-and-excludes`: a grant with `act: Merge` and `excludes: [group-a/x]`; a
   `DecideRequest` for merge on `group-a/x` naming it is refused `NoGrantCovers`,
   and one for merge on `group-a/y` is decided.
3. `scripts/check-layers.sh` passes with `Condition` in `agentic.shared`, and the trigger scenarios
   and the simulator's trigger-condition tests pass unchanged.
4. `sim check` accepts an authority part with `open_ended: true` and a typed `condition`.
5. `sim check` refuses an authority part whose `condition` is a string (`setting_invalid`).
6. `ess specify validate --path blocks --strict-requires` and `task check:blocks` pass; tests through
   `slot`, no test over 60 s, the test step within 120 s.

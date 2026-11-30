---
format: aep.planning-md/3
id: story:standing-grants
kind: story
status: proposed
title: 'Standing grants: open-ended, a typed act, a typed condition and exclusions'
relations:
- decomposes: epic:building-blocks
- informed_by: story:governance-types
scope:
- confidence: cited
  path: blocks/6-governance/authority.yaml
- confidence: cited
  path: blocks/scenarios/authority
- confidence: cited
  path: blocks/settings.yaml
- confidence: cited
  path: crates/agenticspec-sim/src/settings.rs
- confidence: cited
  path: crates/agenticspec-sim/tests
revision: 3
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T23:00:36Z", actor: "human:operator", revision: 2}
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
- `condition` typed as `agentic.trigger.Condition` (the all/any struct at `trigger.yaml:91`);
  `excludes` a list of scopes and flags.
- Authority part settings `act`, `condition`, `excludes`, `open_ended: true`, checked by `sim
  check` as the block checks them.

## Acceptance

- Scenario `open-ended-grant`: `GrantAuthority` with no `expires_at` is `granted` and still active
  at any later time.
- Scenario `deny-dominates` (with `story:governance-types`): an active Allow (merge, `group-a/*`)
  and an active Deny (merge, `group-a/x`); `DecideRequest` for merge on `group-a/x` naming the
  Allow is refused `Forbidden`.
- `sim check` accepts an authority part with `open_ended: true` and a `condition`, and refuses a
  `condition` that is not the typed form.
- `ess specify validate --path blocks --strict-requires` and `task check:blocks` pass; tests through
  `slot`, no test over 60 s, the test step within 120 s.

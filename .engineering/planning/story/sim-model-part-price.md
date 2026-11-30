---
format: aep.planning-md/3
id: story:sim-model-part-price
kind: story
status: proposed
title: The simulator prices a call by its model part's price
relations:
- decomposes: epic:simulator-and-search
- depends_on: story:sim-model-billing
scope:
- confidence: cited
  path: CHANGELOG.md
- confidence: cited
  path: blocks/settings.yaml
- confidence: cited
  path: crates/agenticspec-docs/src/arch.rs
- confidence: cited
  path: crates/agenticspec-sim/src/settings.rs
- confidence: cited
  path: crates/agenticspec-sim/src/sim.rs
- confidence: cited
  path: crates/agenticspec-sim/tests/cases/billing.rs
- confidence: cited
  path: crates/agenticspec-sim/tests/cases/settings.rs
- confidence: inferred
  path: docs/architectures/index.md
- confidence: inferred
  path: docs/blocks/2-intelligence/model.md
- confidence: inferred
  path: website/static/catalog
revision: 7
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T23:00:43Z", actor: "human:operator", revision: 2}
---
## Problem

R156 (adopter's R21, G22): an adopter modelling an operations setup, read against main 658f9d7.
Two models on one route cost what each model's part states. Example: route R serves a cheap and an
expensive model.

What is already there, not repeated here:

- A model is priced per token only when its `billing` is `metered` (`story:sim-model-billing`,
  implemented; `crates/agenticspec-sim/src/sim.rs:766-769`); the result names each model part's
  `tokens_<class>`, `calls`, `cost_usd` and `billing` (`crates/agenticspec-sim/tests/cases/billing.rs:67-111`).
- The block's `agentic.model.Model` has `price: agentic.model.TokenPrice`, four classes (`input`,
  `cache_read`, `cache_write`, `output`) per million tokens (`blocks/2-intelligence/model.yaml:64-73`,
  `:124-125`). Route terms (`auth`, `billing`, batch o) do not price a call.

What remains: the simulator prices a call by its model part's route alone,
`profile.prices.get(route)` (`sim.rs:758-765`), so two model parts on one route cost the same, and
a model part on a route the profile does not price is refused.

## Outcome

- Model part setting `price`, new setting type `price`: a map with the four classes of
  `agentic.model.TokenPrice`, each a number of at least 0, and optional `per` (`1M_tokens_usd`, the
  default, `1K_tokens_usd` or `token_usd`), the form of a profile's price
  (`crates/agenticspec-sim/src/profile.rs:357-369`).
- A call to a model part with `price` is priced by it; the profile's route price applies only to a
  part without one, and a route the profile does not price is refused only then.
- A model whose `billing` is not `metered` costs nothing per token, with or without `price`.

## Scope

- `blocks/settings.yaml`: `price` on `model` (lines 55-60), and the type `price` in the summary
  (lines 6-13).
- `crates/agenticspec-sim/src/settings.rs`: `Kind::Price`, its parse (`:432-447`), check, `describe`
  and `name` (`:629`, `:652-661`).
- `crates/agenticspec-sim/src/sim.rs`: `PART_READS` (`:491`) and `routes` (`:708-781`).
- `crates/agenticspec-sim/tests/cases/billing.rs` and `tests/cases/settings.rs`.
- `crates/agenticspec-docs/src/arch.rs:796` and, through `task docs:generate`,
  `docs/architectures/index.md` and `docs/blocks/2-intelligence/model.md`.
- `website/static/catalog/*/sources.sha256`, rewritten by `task catalog:generate` (they digest
  `sim.rs`, `settings.rs` and `blocks/settings.yaml`); every `result.json` keeps its bytes.
- `CHANGELOG.md`.

## Shared surfaces

`story:sim-runtime-process-steps` edits other parts of `sim.rs`, the `runtime` and `process`
entries of `blocks/settings.yaml` and the same catalog digests; `story:durable-state-readers` and
`story:posting-rules` edit other entries of `blocks/settings.yaml`, and `story:posting-rules`
`settings.rs`. The digests are regenerated once after the merges.

## Not in this story

- A price per route in the architecture document: the route's price stays the profile's.
- A price for thinking tokens: `TokenPrice` has no class for it (`model.yaml:75-77`).
- An experiment that mutates `price`.
- Nothing here is stated in ESS, so no ESS blocker applies.

## Acceptance

Architecture `TWO_PRICES` in `billing.rs`: `TWO_MODELS` (`billing.rs:24-36`) with both models on
route `frontier`, `billing: metered`, `cheap` with `price: {input: 1, cache_read: 0.1, cache_write:
1.25, output: 5}` and `dear` with `price: {input: 10, cache_read: 1, cache_write: 12.5, output:
50}`.

1. `settings::table().setting("model", "price")` has the type named `price` and no default (test
   in `settings.rs`).
2. `agenticspec sim check` on `TWO_PRICES`: no refusal.
3. `sim check` refuses `setting_invalid` on the part for each of: `price: {input: 1}` (a class
   missing), `output: -1`, an extra key `thinking: 1`, `per: per_hour`, `price: "1"`.
4. A run of `TWO_PRICES`: `per_part.cheap.cost_usd` = Σ `tokens_<c>` × (1, 0.1, 1.25, 5) / 10⁶
   over the four classes, relative error below 10⁻⁹.
5. Same run: `per_part.dear.cost_usd` = Σ `tokens_<c>` × (10, 1, 12.5, 50) / 10⁶, relative error
   below 10⁻⁹.
6. `TWO_PRICES` with `dear` on route `unpriced`, which the profile does not price: the run is not
   refused, and item 5 holds.
7. `TWO_PRICES` with `price` removed from `dear` and its route `unpriced`: the run is refused with
   "route `unpriced` has no price in the profile", as today.
8. `TWO_PRICES` with `dear` on `billing: subscription`: `per_part.dear.cost_usd` is 0 and its
   tokens are counted.
9. The tests of `billing.rs` without `price` pass unchanged, and every committed
   `website/static/catalog/*/result.json` keeps its bytes; `task check:docs` passes after
   `task catalog:generate` and `task docs:generate`.
10. `task check` passes for the steps `test`, `check:docs` and `check:rust`. Each new test under
    5 s.
11. The test step: no test over 60 s, the step within 120 s.

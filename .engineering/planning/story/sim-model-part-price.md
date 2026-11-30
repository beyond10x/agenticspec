---
format: aep.planning-md/3
id: story:sim-model-part-price
kind: story
status: implemented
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
  path: bundles/sources.sha256
- confidence: cited
  path: crates/agenticspec-docs/src/arch.rs
- confidence: cited
  path: crates/agenticspec-sim/src/marked.rs
- confidence: cited
  path: crates/agenticspec-sim/src/profile.rs
- confidence: cited
  path: crates/agenticspec-sim/src/settings.rs
- confidence: cited
  path: crates/agenticspec-sim/src/sim.rs
- confidence: cited
  path: crates/agenticspec-sim/tests/cases/best.rs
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
revision: 16
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T23:00:43Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-30T11:05:00Z", actor: "human:operator", revision: 15}
- {from: "active", to: "implemented", at: "2026-11-30T14:19:44Z", actor: "human:operator", revision: 16, decided_on: {"recorded":{"test_result":1}}}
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

- Model part setting `price`, new setting type `price`: a map with exactly the four classes of
  `agentic.model.TokenPrice`, each a number of at least 0, in decimal USD per million tokens: the
  unit of a profile's default `per`, `1M_tokens_usd` (`crates/agenticspec-sim/src/profile.rs:357-369`),
  so a part price and a route price of the profile read alike. It is not the block's unit:
  `TokenPrice` holds each class as `agentic.shared.Money` in micro-USD per million tokens
  (`blocks/2-intelligence/model.yaml:64-73`, `blocks/0-foundation/shared.yaml:166-171`), so a
  part's `cache_write: 1.25` is 1 250 000 micro-USD in a `TokenPrice`. A part price takes no
  `per`: R156 needs one unit.
- The conversion of a price to USD per token is one function of `profile.rs`,
  `token_prices(price, per) -> [f64; 4]` (the classes of `TOKEN_CLASSES`, `profile.rs:84`, each
  divided by `per`), taken out of the profile's parse (`profile.rs:367-370`). The profile calls it
  with the `per` it reads; `routes` calls it with 10⁶ for a part's `price`.
- A call to a model part with `price` is priced by it; the profile's route price applies only to a
  part without one, and a route the profile does not price is refused only then.
- A model whose `billing` is not `metered` costs nothing per token, with or without `price`.

The experiment search keeps a part's `price` fixed: under `optimize: all` it varies every
non-zero number of an architecture (`crates/agenticspec-sim/src/marked.rs:121-170`), and a
search scored partly on cost would lower prices, which a design cannot choose. A price is skipped
the way a requirement's target is (`marked.rs`, "a constraint of the search, never a place of
it"). Decision D-r4, 2026-11-30, taken on default. The skip applies only to the default places of
`optimize: all`: `walk` reads a model part's `price` as with `all` false, so an explicit
`{value, vary}` marker inside `price` is still a place of the search; an author who marks a price
does so on purpose, for instance to compare two offers.

## Scope

- `blocks/settings.yaml`: `price` on `model` (lines 55-60), and the type `price` in the summary
  (lines 6-13).
- `crates/agenticspec-sim/src/settings.rs`: `Kind::Price`, its parse (`:432-447`), check, `describe`
  and `name` (`:629`, `:652-661`).
- `crates/agenticspec-sim/src/profile.rs`: `token_prices`, and the price loop of `Profile::parse`
  (`:352-372`) calling it.
- `crates/agenticspec-sim/src/sim.rs`: `PART_READS` (`:491`) and `routes` (`:708-781`).
- `crates/agenticspec-sim/src/marked.rs`: `walk` (`:121-170`) skips the default places under a
  model part's `price`.
- `crates/agenticspec-sim/tests/cases/best.rs`: the tests of acceptance 11 and 12, beside the
  tests that already call `collect` (`best.rs:9`).
- `crates/agenticspec-sim/tests/cases/billing.rs`, and `tests/cases/settings.rs`: one new test,
  `a_price_setting_maps_the_four_token_classes_to_prices`, placed right after
  `a_shares_setting_maps_parts_to_shares` (`settings.rs:182-197`), among the tests of one setting
  type each.
- `crates/agenticspec-docs/src/arch.rs`: the Models bullet only (`:796-800`) of the string literal
  of "What the simulator models", and, through `task docs:generate`,
  `docs/architectures/index.md` and `docs/blocks/2-intelligence/model.md`.
- `website/static/catalog/*/sources.sha256`, rewritten by `task catalog:generate` (they digest
  `sim.rs`, `settings.rs`, `profile.rs`, `marked.rs` and `blocks/settings.yaml`); every
  `result.json` keeps its
  bytes.
- `bundles/sources.sha256`, generated: rewritten by `task bundles:generate` (it digests every `.rs`
  under `crates/agenticspec-sim/src`, among them `sim.rs`, `settings.rs` and `profile.rs`).
- `CHANGELOG.md`.

## Shared surfaces

`story:sim-runtime-process-steps` edits other parts of `sim.rs`, the `runtime` and `process`
entries of `blocks/settings.yaml`, the same catalog digests and `bundles/sources.sha256`, and the
same string literal of `crates/agenticspec-docs/src/arch.rs`: this story edits only the Models
bullet (`:796-800`), that story only the Runtimes bullet (`:801-803`); the two bullets are adjacent
lines, so the second of the two to merge rebases on the first. `story:durable-state-readers` adds
its `state_readers` test to `tests/cases/settings.rs` beside
`a_runtime_part_with_durable_state_may_name_the_outside_writers_of_it` (`settings.rs:226-302`);
this story's test goes after `a_shares_setting_maps_parts_to_shares` (`:182-197`), so the two
insertions are about 100 lines apart. `story:durable-state-readers` and `story:posting-rules` edit
other entries of `blocks/settings.yaml`, and `story:posting-rules` `src/settings.rs`. The digests
are regenerated once after the merges.

## Not in this story

- A price per route in the architecture document: the route's price stays the profile's
  (`prices`, `profile.rs:352-372`). R156 asks that two models on one route cost what each model's
  part states, which the part's `price` gives; a route price in the architecture would be a second
  place for what the profile's `prices` already holds. None planned: no adopter has asked for one.
- A price for thinking tokens: `TokenPrice` has no class for it (`model.yaml:75-77`).
- Nothing here is stated in ESS, so no ESS blocker applies.

## Acceptance

Architecture `TWO_PRICES` in `billing.rs`: `TWO_MODELS` (`billing.rs:24-36`) with both models on
route `frontier`, `billing: metered`, `cheap` with `price: {input: 1, cache_read: 0.1, cache_write:
1.25, output: 5}` and `dear` with `price: {input: 10, cache_read: 1, cache_write: 12.5, output:
50}`.

1. `settings::table().setting("model", "price")` has the type named `price` and no default (test
   `a_price_setting_maps_the_four_token_classes_to_prices` in `settings.rs`).
2. `agenticspec sim check` on `TWO_PRICES`: no refusal.
3. `sim check` refuses `setting_invalid` on the part for each of: `price: {input: 1}` (a class
   missing), `output: -1`, an extra key `thinking: 1`, `per: 1M_tokens_usd` (a part price takes
   no `per`), `price: "1"`.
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
   `website/static/catalog/*/result.json` keeps its bytes: after `task catalog:generate`,
   `git diff --exit-code -- 'website/static/catalog/*/result.json'` exits 0; `task check:docs`
   passes after `task catalog:generate` and `task docs:generate`.
10. `task bundles:generate` rewrites `bundles/sources.sha256`, and `task check:bundles` passes.
    `task check` passes for the steps `test`, `check:bundles`, `check:docs` and `check:rust`. Each
    new test under 5 s.
11. `marked::collect(&architecture, true)` (the places of `optimize: all`) on `TWO_PRICES` lists no
    path under `parts.cheap.price` or `parts.dear.price`, and still lists `parts.worker.count` (new
    test in `crates/agenticspec-sim/tests/cases/best.rs`, which already calls `collect`;
    `TWO_PRICES` is `pub(super)` in `billing.rs`, as `PROCESS` is in `fidelity.rs:121`).
12. `TWO_PRICES` with `cheap`'s `price.input` an explicit marker `{value: 1, vary: [1, 2]}`:
    `marked::collect(&architecture, true)` lists `parts.cheap.price.input` with the range `[1, 2]`,
    and no other path under a `price` (new test in `best.rs`).
13. The test step: no test over 60 s, the step within 120 s.

//! A model's `billing`: a call is priced per token only when its model is `metered`; a model on a
//! subscription or with no billing adds no cost per token, and its tokens are still counted. A
//! model part that sets `price` is priced by it, not by its route.

use super::common::{PROFILE, yaml};
use agenticspec_sim::check::check;
use agenticspec_sim::{Experiment, run};
use serde_json::{Value, json};

const EXPERIMENT: &str = r#"
format: agenticspec-experiment/1
experiment: billing
architecture: billing.yaml
profile: billing-profile.yaml
horizon: 4h
seeds: 1
seed: 5
optimize: marked
search:
  mode: exhaustive
  limit: 1
  weights: { tasks_done: 1, cost_usd: -0.01 }
"#;

/// One worker kind that reaches a metered model and a model on a subscription.
const TWO_MODELS: &str = r#"
format: agenticspec-architecture/1
architecture: billing
parts:
  owner:  { block: principal, kind: human }
  worker: { block: agent, count: 2 }
  big:    { block: model, route: frontier, billing: metered }
  small:  { block: model, route: fast, billing: subscription }
links:
  - { from: owner,  to: worker, carries: prompt }
  - { from: worker, to: big,    carries: model_call }
  - { from: worker, to: small,  carries: model_call }
"#;

/// Two metered models on one route, each priced by its own part (`price`, USD per million tokens).
pub(super) const TWO_PRICES: &str = r#"
format: agenticspec-architecture/1
architecture: billing
parts:
  owner:  { block: principal, kind: human }
  worker: { block: agent, count: 2 }
  cheap:  { block: model, route: frontier, billing: metered, price: { input: 1, cache_read: 0.1, cache_write: 1.25, output: 5 } }
  dear:   { block: model, route: frontier, billing: metered, price: { input: 10, cache_read: 1, cache_write: 12.5, output: 50 } }
links:
  - { from: owner,  to: worker, carries: prompt }
  - { from: worker, to: cheap,  carries: model_call }
  - { from: worker, to: dear,   carries: model_call }
"#;

const CLASSES: [&str; 4] = ["input", "cache_read", "cache_write", "output"];

fn outcome(arch: &Value) -> Result<Value, String> {
    let mut profile = yaml(PROFILE);
    profile["prices"]["fast"] = json!({ "input": 1.0, "cache_read": 0.1, "cache_write": 1.25, "output": 5.0, "per": "1M_tokens_usd" });
    let e = Experiment::from_docs(yaml(EXPERIMENT), arch.clone(), profile)?;
    Ok(run(&e, 1)?["baseline"].clone())
}

fn base(arch: &Value) -> Value {
    outcome(arch).unwrap()
}

fn kpi(b: &Value, name: &str) -> f64 {
    b["kpis"][name]["value"]
        .as_f64()
        .unwrap_or_else(|| panic!("KPI {name} missing"))
}

fn part(b: &Value, part: &str, name: &str) -> f64 {
    b["per_part"][part][name]["value"]
        .as_f64()
        .unwrap_or_else(|| panic!("{part}.{name} missing in {}", b["per_part"][part]))
}

fn tokens(b: &Value, model: &str) -> f64 {
    CLASSES
        .iter()
        .map(|c| part(b, model, &format!("tokens_{c}")))
        .sum()
}

#[test]
fn only_a_metered_model_is_priced_per_token() {
    let b = base(&yaml(TWO_MODELS));
    assert!(
        part(&b, "small", "calls") > 0.0,
        "the subscription model is called"
    );
    assert!(tokens(&b, "small") > 0.0, "its tokens are counted");
    assert_eq!(
        part(&b, "small", "cost_usd"),
        0.0,
        "and cost nothing per token"
    );
    let want: f64 = CLASSES
        .iter()
        .zip([5.0, 0.5, 6.25, 25.0])
        .map(|(c, p)| part(&b, "big", &format!("tokens_{c}")) * p / 1e6)
        .sum();
    let big = part(&b, "big", "cost_usd");
    assert!(want > 0.0);
    assert!((big - want).abs() < 1e-9 * want, "big: {big} vs {want}");
    // The cost of the run is the metered model's tokens and the agents' time, nothing more.
    let calls = kpi(&b, "cost_usd") - kpi(&b, "agent_time_cost_usd");
    assert!((calls - big).abs() < 1e-9 * big, "calls: {calls} vs {big}");
    assert!((part(&b, "worker", "cost_usd") - big).abs() < 1e-9 * big);
    // Every token is counted, the unpriced ones too.
    for c in CLASSES {
        let name = format!("tokens_{c}");
        assert_eq!(
            kpi(&b, &name),
            part(&b, "big", &name) + part(&b, "small", &name),
            "{name}"
        );
    }
    // The result names each model's billing beside its cost.
    assert_eq!(b["per_part"]["big"]["billing"], json!("metered"));
    assert_eq!(b["per_part"]["small"]["billing"], json!("subscription"));

    // `none` adds no cost per token either.
    let mut none = yaml(TWO_MODELS);
    none["parts"]["small"]["billing"] = json!("none");
    let n = base(&none);
    assert!(tokens(&n, "small") > 0.0);
    assert_eq!(part(&n, "small", "cost_usd"), 0.0);
    assert_eq!(n["per_part"]["small"]["billing"], json!("none"));
}

#[test]
fn a_model_without_billing_is_metered_and_the_result_names_no_billing() {
    let mut metered = yaml(TWO_MODELS);
    metered["parts"]["small"]["billing"] = json!("metered");
    let mut unset = metered.clone();
    for m in ["big", "small"] {
        unset["parts"][m].as_object_mut().unwrap().remove("billing");
    }
    let (m, u) = (base(&metered), base(&unset));
    assert!(
        part(&u, "small", "cost_usd") > 0.0,
        "the default is metered"
    );
    assert_eq!(m["kpis"], u["kpis"]);
    for p in ["big", "small"] {
        assert_eq!(m["per_part"][p]["billing"], json!("metered"));
        assert!(
            u["per_part"][p].get("billing").is_none(),
            "{}",
            u["per_part"][p]
        );
        let mut named = m["per_part"][p].clone();
        named.as_object_mut().unwrap().remove("billing");
        assert_eq!(named, u["per_part"][p], "{p}");
    }
    // One model that names its billing names the billing of every model.
    let mut one = unset.clone();
    one["parts"]["small"]["billing"] = json!("subscription");
    let o = base(&one);
    assert_eq!(o["per_part"]["big"]["billing"], json!("metered"));
    assert_eq!(o["per_part"]["small"]["billing"], json!("subscription"));
}

/// The cost a model part's tokens come to at `prices` (USD per million tokens, per class).
fn priced(b: &Value, model: &str, prices: [f64; 4]) -> f64 {
    CLASSES
        .iter()
        .zip(prices)
        .map(|(c, p)| part(b, model, &format!("tokens_{c}")) * p / 1e6)
        .sum()
}

fn near(got: f64, want: f64, what: &str) {
    assert!(want > 0.0, "{what}: nothing to price");
    assert!((got - want).abs() < 1e-9 * want, "{what}: {got} vs {want}");
}

const CHEAP: [f64; 4] = [1.0, 0.1, 1.25, 5.0];
const DEAR: [f64; 4] = [10.0, 1.0, 12.5, 50.0];

#[test]
fn two_models_on_one_route_cost_what_each_part_prices() {
    let arch = yaml(TWO_PRICES);
    assert_eq!(check(&arch), Vec::new(), "TWO_PRICES checks clean");
    let b = base(&arch);
    near(
        part(&b, "cheap", "cost_usd"),
        priced(&b, "cheap", CHEAP),
        "cheap",
    );
    near(
        part(&b, "dear", "cost_usd"),
        priced(&b, "dear", DEAR),
        "dear",
    );
}

#[test]
fn a_part_price_needs_no_route_price_and_without_one_the_route_must_be_priced() {
    let mut unpriced = yaml(TWO_PRICES);
    unpriced["parts"]["dear"]["route"] = json!("unpriced");
    let b = outcome(&unpriced).expect("a part with a price needs no route price");
    near(
        part(&b, "dear", "cost_usd"),
        priced(&b, "dear", DEAR),
        "dear",
    );

    unpriced["parts"]["dear"]
        .as_object_mut()
        .unwrap()
        .remove("price");
    let err = outcome(&unpriced).expect_err("a part without a price takes the route's");
    assert!(
        err.contains("route `unpriced` has no price in the profile"),
        "{err}"
    );
}

#[test]
fn a_priced_model_on_a_subscription_costs_nothing_per_token() {
    let mut sub = yaml(TWO_PRICES);
    sub["parts"]["dear"]["billing"] = json!("subscription");
    let b = base(&sub);
    assert!(tokens(&b, "dear") > 0.0, "its tokens are counted");
    assert_eq!(part(&b, "dear", "cost_usd"), 0.0);
    near(
        part(&b, "cheap", "cost_usd"),
        priced(&b, "cheap", CHEAP),
        "cheap",
    );
}

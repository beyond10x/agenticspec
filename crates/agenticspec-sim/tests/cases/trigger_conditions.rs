//! The condition of an `on_event` trigger (`agentic.trigger.Condition`): the simulator evaluates
//! a comparison on a field its events carry (`part`), takes a declared share
//! (`condition_share`) of the events that match for a comparison on a field they do not carry,
//! and `sim check` refuses what the simulator cannot evaluate.

use super::common::{PROFILE, repo_root, scratch, yaml};
use agenticspec_sim::cli;
use agenticspec_sim::marked::resolve;
use agenticspec_sim::profile::Profile;
use agenticspec_sim::sim::{Model, RunOut, simulate};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

/// Three lanes emit onto an event bus; the trigger listens on the bus and wakes a notifier
/// runtime that calls a model.
const LANES: &str = r#"
format: agenticspec-architecture/1
architecture: lanes
parts:
  owner:    { block: principal, kind: human }
  lane-a:   { block: agent, role: quick }
  lane-b:   { block: agent, role: quick }
  lane-c:   { block: agent, role: quick }
  bus:      { block: channel, kind: event, distribution: topic }
  on_done:  { block: trigger, kind: on_event, event_name: agentic.work.TaskCompleted, source: bus, policy: parallel, max_parallel: 100000, task_template: notice }
  notifier: { block: runtime, role: notify, count: 64 }
  model:    { block: model, route: frontier }
links:
  - { from: owner,    to: lane-a,   carries: prompt }
  - { from: owner,    to: lane-b,   carries: prompt }
  - { from: owner,    to: lane-c,   carries: prompt }
  - { from: lane-a,   to: bus,      carries: event }
  - { from: lane-b,   to: bus,      carries: event }
  - { from: lane-c,   to: bus,      carries: event }
  - { from: on_done,  to: notifier, carries: trigger }
  - { from: lane-a,   to: model,    carries: model_call }
  - { from: lane-b,   to: model,    carries: model_call }
  - { from: lane-c,   to: model,    carries: model_call }
  - { from: notifier, to: model,    carries: model_call }
"#;

const EXPERIMENT: &str = r#"
format: agenticspec-experiment/1
experiment: conditions
architecture: lanes.yaml
profile: lanes-profile.yaml
horizon: 8h
seeds: 1
seed: 7
optimize: marked
search:
  mode: exhaustive
  limit: 4
  weights: { tasks_done: 1 }
"#;

const HORIZON: f64 = 8.0 * 3600.0;

fn profile(tasks_per_hour: f64) -> Value {
    let mut p = yaml(PROFILE);
    p["roles"]["quick"] = json!({
        "task_turns": 1, "turn_seconds": 120,
        "tokens_per_turn": { "input": 1000, "output": 100 }
    });
    p["roles"]["notify"] = json!({
        "task_turns": 1, "turn_seconds": 5,
        "tokens_per_turn": { "input": 1000, "output": 100 }
    });
    p["load"] = json!({ "tasks_per_hour": tasks_per_hour });
    p
}

/// `arch` with the lanes `keep` only: the others and their links removed.
fn lanes(keep: &[&str]) -> Value {
    let mut a = yaml(LANES);
    let gone: Vec<String> = ["lane-a", "lane-b", "lane-c"]
        .into_iter()
        .filter(|l| !keep.contains(l))
        .map(str::to_string)
        .collect();
    let parts = a["parts"].as_object_mut().unwrap();
    for g in &gone {
        parts.remove(g);
    }
    a["links"].as_array_mut().unwrap().retain(|l| {
        !gone
            .iter()
            .any(|g| l["from"] == g.as_str() || l["to"] == g.as_str())
    });
    a
}

fn with_condition(mut a: Value, condition: Value, share: Option<f64>) -> Value {
    a["parts"]["on_done"]["condition"] = condition;
    if let Some(s) = share {
        a["parts"]["on_done"]["condition_share"] = json!(s);
    }
    a
}

fn try_run(arch: &Value, tasks_per_hour: f64, bursts: &[(f64, usize)]) -> Result<RunOut, String> {
    let profile = Profile::parse(&profile(tasks_per_hour)).unwrap();
    let built = resolve(arch, &serde_json::Map::new()).unwrap();
    let model = Model::build(&built, &profile, HORIZON, &[], bursts)?;
    Ok(simulate(&model, 7, true))
}

fn run(arch: &Value) -> RunOut {
    try_run(arch, 120.0, &[]).unwrap_or_else(|e| panic!("refused: {e}"))
}

/// The times of the events of `kind` at `part`, in order.
fn times(out: &RunOut, part: &str, kind: &str) -> Vec<f64> {
    let mut t: Vec<f64> = out
        .timeline
        .iter()
        .filter(|s| s.part == part && s.kind == kind)
        .map(|s| s.t)
        .collect();
    t.sort_by(f64::total_cmp);
    t
}

fn fired(out: &RunOut) -> Vec<f64> {
    times(out, "on_done", "trigger_fired")
}

fn firings(out: &RunOut) -> f64 {
    out.per_part["on_done"]["firings"]
}

fn cmp(field: &str, op: &str, value: &str) -> Value {
    json!({ "field": field, "op": op, "value": value })
}

#[test]
fn condition_false_no_firing() {
    let only_a = json!({ "all": [cmp("part", "Equal", "lane-a")] });
    let out = run(&with_condition(lanes(&["lane-a", "lane-b"]), only_a, None));
    let (a, b) = (
        times(&out, "lane-a", "task_done"),
        times(&out, "lane-b", "task_done"),
    );
    assert!(!a.is_empty() && !b.is_empty(), "both lanes ship tasks");
    assert_eq!(
        fired(&out),
        a,
        "one firing per event at lane-a, none at lane-b"
    );
    assert_eq!(firings(&out), a.len() as f64);
    let not_a = json!({ "all": [cmp("part", "NotEqual", "lane-a")] });
    let out = run(&with_condition(lanes(&["lane-a", "lane-b"]), not_a, None));
    assert_eq!(fired(&out), times(&out, "lane-b", "task_done"));
}

#[test]
fn condition_any() {
    let a_or_c = json!({ "any": [cmp("part", "Equal", "lane-a"), cmp("part", "Equal", "lane-c")] });
    let out = run(&with_condition(
        lanes(&["lane-a", "lane-b", "lane-c"]),
        a_or_c,
        None,
    ));
    assert!(!times(&out, "lane-b", "task_done").is_empty());
    let mut want = times(&out, "lane-a", "task_done");
    want.extend(times(&out, "lane-c", "task_done"));
    want.sort_by(f64::total_cmp);
    assert!(!times(&out, "lane-c", "task_done").is_empty());
    assert_eq!(
        fired(&out),
        want,
        "fires at lane-a and lane-c, not at lane-b"
    );
}

/// A trigger on every arrival at `lane-a`: 1,000 tasks arrive at once and none after.
fn arrivals(condition: Option<(Value, f64)>) -> RunOut {
    let mut a = lanes(&["lane-a"]);
    a["parts"]["on_done"]["event_name"] = json!("agentic.work.TaskCreated");
    a["parts"]["on_done"]["source"] = json!("lane-a");
    a["links"]
        .as_array_mut()
        .unwrap()
        .retain(|l| l["to"] != "bus");
    a["parts"].as_object_mut().unwrap().remove("bus");
    if let Some((c, s)) = condition {
        a = with_condition(a, c, Some(s));
    }
    try_run(&a, 0.0, &[(0.0, 1000)]).unwrap_or_else(|e| panic!("refused: {e}"))
}

#[test]
fn condition_share() {
    assert_eq!(firings(&arrivals(None)), 1000.0, "1,000 matched events");
    let gold = || {
        Some((
            json!({ "all": [cmp("customer_tier", "Equal", "gold")] }),
            0.25,
        ))
    };
    let n = firings(&arrivals(gold()));
    assert!((220.0..=280.0).contains(&n), "{n} firings of 1,000");
    assert_eq!(
        firings(&arrivals(gold())),
        n,
        "the same seed, the same count"
    );
}

#[test]
fn condition_share_mixed() {
    let c =
        json!({ "all": [cmp("part", "Equal", "lane-a"), cmp("customer_tier", "Equal", "gold")] });
    let out = run(&with_condition(lanes(&["lane-a", "lane-b"]), c, Some(1.0)));
    let a = times(&out, "lane-a", "task_done");
    assert!(!a.is_empty() && !times(&out, "lane-b", "task_done").is_empty());
    assert_eq!(fired(&out), a, "every event at lane-a, none at lane-b");
}

#[test]
fn condition_share_spend() {
    let all = run(&lanes(&["lane-a", "lane-b", "lane-c"]));
    let c = json!({ "all": [cmp("customer_tier", "Equal", "gold")] });
    let half = run(&with_condition(
        lanes(&["lane-a", "lane-b", "lane-c"]),
        c,
        Some(0.5),
    ));
    let (n, m) = (firings(&all), firings(&half));
    assert!(n > 500.0, "{n} firings without a condition");
    assert!(
        (0.45 * n..=0.55 * n).contains(&m),
        "{m} firings of {n} under a share of 0.5"
    );
    let (cost, cost_half) = (
        all.per_part["notifier"]["cost_usd"],
        half.per_part["notifier"]["cost_usd"],
    );
    assert!(cost > 0.0);
    assert!(
        (0.4 * cost..=0.6 * cost).contains(&cost_half),
        "notifier books {cost_half} of {cost} USD"
    );
}

// sim check

/// `arch` written to a scratch directory with a profile and an experiment beside it.
fn written(name: &str, arch: &Value) -> PathBuf {
    let dir = scratch(&format!("trigger-conditions-{name}"));
    std::fs::write(dir.join("lanes.yaml"), arch.to_string()).unwrap();
    std::fs::write(dir.join("lanes-profile.yaml"), profile(120.0).to_string()).unwrap();
    std::fs::write(dir.join("exp.yaml"), EXPERIMENT).unwrap();
    dir
}

/// The refusal of `sim check` of `arch`: its detail, which names each rule.
fn refused(name: &str, arch: &Value) -> String {
    let dir = written(name, arch);
    let r = cli::check(&dir.join("lanes.yaml")).expect_err("sim check refuses");
    assert_eq!(r.code, "architecture_refused", "{r:?}");
    r.detail
}

fn refuses_with(name: &str, arch: &Value, rule: &str) {
    let detail = refused(name, arch);
    assert!(
        detail.contains(&format!("{rule}: part `on_done`")),
        "{rule}: {detail}"
    );
}

#[test]
fn an_event_the_simulation_does_not_emit_is_refused_by_check_and_run() {
    let mut a = lanes(&["lane-a"]);
    a["parts"]["on_done"]["event_name"] = json!("agentic.x.NotEmitted");
    refuses_with("event-unknown", &a, "event_unknown");
    let dir = written("event-unknown-run", &a);
    let mut log = Vec::new();
    let r = cli::run(
        &dir.join("exp.yaml"),
        &dir.join("out"),
        Some(1),
        false,
        &mut log,
    )
    .expect_err("sim run refuses it");
    assert!(r.detail.contains("agentic.x.NotEmitted"), "{r:?}");
}

#[test]
fn an_order_on_part_is_refused() {
    let c = json!({ "all": [cmp("part", "Less", "lane-a")] });
    refuses_with(
        "op-unsupported",
        &with_condition(lanes(&["lane-a"]), c, None),
        "op_unsupported",
    );
}

#[test]
fn an_uncarried_field_without_a_share_is_refused() {
    let c = json!({ "all": [cmp("customer_tier", "Equal", "gold")] });
    refuses_with(
        "unmodelled",
        &with_condition(lanes(&["lane-a"]), c, None),
        "condition_unmodelled",
    );
}

#[test]
fn a_share_outside_0_to_1_is_refused() {
    let c = json!({ "all": [cmp("customer_tier", "Equal", "gold")] });
    refuses_with(
        "share-invalid",
        &with_condition(lanes(&["lane-a"]), c, Some(1.5)),
        "share_invalid",
    );
}

#[test]
fn a_share_beside_a_condition_on_carried_fields_only_is_refused() {
    let c = json!({ "all": [cmp("part", "Equal", "lane-a")] });
    refuses_with(
        "share-unused",
        &with_condition(lanes(&["lane-a"]), c, Some(0.5)),
        "share_unused",
    );
}

#[test]
fn a_modelled_condition_checks() {
    let c =
        json!({ "all": [cmp("part", "Equal", "lane-a"), cmp("customer_tier", "Equal", "gold")] });
    let dir = written(
        "modelled",
        &with_condition(lanes(&["lane-a"]), c, Some(0.5)),
    );
    cli::check(&dir.join("lanes.yaml")).unwrap();
}

#[test]
fn the_operators_are_those_of_the_block_and_the_carried_ones_among_them() {
    let ops: Vec<&str> = agenticspec_sim::settings::OPS
        .iter()
        .map(|(w, _)| *w)
        .collect();
    assert_eq!(
        agenticspec_sim::settings::enum_variants("agentic.trigger.ComparisonOp").unwrap(),
        ops
    );
    for f in agenticspec_sim::events::CARRIED {
        assert!(f.ops.iter().all(|o| ops.contains(o)), "{f:?}");
    }
}

/// The document of the contract case with the model path its agent lacks there (that case
/// derives a contract and never checks the document), so `sim check` reads its trigger.
fn contract_runs() -> Value {
    let mut doc = super::contract::runs();
    doc["links"]
        .as_array_mut()
        .unwrap()
        .push(json!({ "from": "a", "to": "g", "carries": "model_call" }));
    doc
}

fn checks(path: &Path) {
    cli::check(path).unwrap_or_else(|e| panic!("{}: {e:?}", path.display()));
}

#[test]
fn the_committed_experiments_and_the_on_event_triggers_of_the_cases_check() {
    let root = repo_root();
    let mut n = 0;
    for e in std::fs::read_dir(root.join("experiments"))
        .unwrap()
        .flatten()
    {
        let doc = yaml(&std::fs::read_to_string(e.path()).unwrap());
        checks(
            &root
                .join("experiments")
                .join(doc["architecture"].as_str().unwrap()),
        );
        n += 1;
    }
    assert!(n >= 6, "{n} experiments");
    for (name, arch) in [
        ("fidelity-on-event", yaml(super::fidelity::ON_EVENT)),
        ("fidelity-woken", yaml(super::fidelity::WOKEN_AND_HANDED)),
        ("fidelity-process", yaml(super::fidelity::PROCESS)),
        ("bus-events", yaml(super::bus_events::BUS)),
        ("contract-runs", contract_runs()),
    ] {
        let dir = scratch(&format!("trigger-conditions-{name}"));
        std::fs::write(dir.join("a.yaml"), arch.to_string()).unwrap();
        checks(&dir.join("a.yaml"));
    }
}

//! Spend caps per run: a runtime's or a budget's `per_run_usd` and an agent's `max_cost` end a
//! run that reaches its cap, the result counts it, and a document without a cap reports nothing
//! new.

use super::common::{PROFILE, yaml};
use agenticspec_sim::check::check;
use agenticspec_sim::contract::derive;
use agenticspec_sim::contract::ports::PortsFile;
use agenticspec_sim::event_log::log;
use agenticspec_sim::profile::Profile;
use agenticspec_sim::sim::{Arrival, Model, RunOut, RunOutcome, Script, TaskScript, simulate};
use serde_json::{Value, json};

/// One agent that works every task, through a gateway to one priced model. A turn of the
/// profile's `coding` role costs 0.0425 USD (2000 input, 20000 cache read, 2000 cache write and
/// 400 output tokens at the `frontier` price).
const ARCH: &str = r#"
format: agenticspec-architecture/1
architecture: capped
parts:
  owner:   { block: principal, kind: human }
  worker:  { block: agent, harness: coding }
  gateway: { block: gateway }
  model:   { block: model, route: frontier }
links:
  - { from: owner,   to: worker,  carries: prompt }
  - { from: worker,  to: gateway, carries: model_call }
  - { from: gateway, to: model,   carries: model_call }
border: [worker]
"#;

const TURN_USD: f64 = 0.0425;

/// One task of 20 model calls and no build, correct when it reports.
fn one_task(part: &str) -> Script {
    Script {
        arrivals: vec![Arrival {
            at: 0.0,
            part: part.to_string(),
            script: Some(TaskScript {
                outcome: Some(RunOutcome::Correct),
                turns: Some(20),
                builds: Some(0),
                ..TaskScript::default()
            }),
        }],
        ..Script::default()
    }
}

fn run(arch: &Value, part: &str, record: bool) -> RunOut {
    let profile = Profile::parse(&yaml(PROFILE)).unwrap();
    let model = Model::build(arch, &profile, 86400.0, &[], &[])
        .unwrap()
        .with_script(one_task(part))
        .unwrap();
    simulate(&model, 1, record)
}

fn part_kpi(r: &RunOut, part: &str, name: &str) -> Option<f64> {
    r.per_part[part].get(name).copied()
}

#[test]
fn a_run_without_a_cap_reports_no_capped_runs() {
    let r = run(&yaml(ARCH), "worker", false);
    assert_eq!(r.kpis["tasks_done"], 1.0);
    assert!(
        (r.kpis["cost_usd"] - 20.0 * TURN_USD).abs() < 1e-9,
        "{}",
        r.kpis["cost_usd"]
    );
    assert!(!r.kpis.contains_key("runs_capped"), "{:?}", r.kpis.keys());
    assert_eq!(part_kpi(&r, "worker", "runs_capped"), None);
}

#[test]
fn an_agents_max_cost_ends_its_run_at_the_cap_and_counts_one_capped_run() {
    let mut a = yaml(ARCH);
    a["parts"]["worker"]["max_cost"] = json!(0.2);
    let r = run(&a, "worker", false);
    assert_eq!(r.kpis["runs_capped"], 1.0);
    assert_eq!(part_kpi(&r, "worker", "runs_capped"), Some(1.0));
    assert_eq!(r.kpis["tasks_done"], 0.0, "a capped run ships nothing");
    // Calls are made while the run has spent less than its cap; the call that would follow is
    // refused, so the run stops within one call past the cap.
    let cost = part_kpi(&r, "worker", "cost_usd").unwrap();
    assert!((0.2..0.2 + TURN_USD).contains(&cost), "{cost}");
    assert_eq!(part_kpi(&r, "worker", "turns"), Some(5.0));
}

#[test]
fn a_cap_above_the_runs_cost_caps_nothing_and_is_still_counted() {
    let mut a = yaml(ARCH);
    a["parts"]["worker"]["max_cost"] = json!(5);
    let r = run(&a, "worker", false);
    assert_eq!(r.kpis["tasks_done"], 1.0);
    assert_eq!(r.kpis["runs_capped"], 0.0);
    assert_eq!(part_kpi(&r, "worker", "runs_capped"), Some(0.0));
}

#[test]
fn a_runtimes_per_run_usd_caps_each_run_it_executes() {
    let mut a = yaml(ARCH);
    a["parts"]["host"] = json!({"block": "runtime", "role": "coding", "per_run_usd": 0.1});
    // The runtime is the only part that works tasks.
    a["parts"].as_object_mut().unwrap().remove("worker");
    a["links"] = json!([
        { "from": "owner",   "to": "host",    "carries": "order" },
        { "from": "host",    "to": "gateway", "carries": "model_call" },
        { "from": "gateway", "to": "model",   "carries": "model_call" },
    ]);
    let r = run(&a, "host", false);
    assert_eq!(part_kpi(&r, "host", "runs_capped"), Some(1.0));
    assert_eq!(part_kpi(&r, "host", "run_steps"), Some(3.0));
    assert_eq!(r.kpis["runs_capped"], 1.0);
}

#[test]
fn a_budgets_per_run_usd_caps_the_runs_whose_calls_pass_the_part_it_grants() {
    let mut a = yaml(ARCH);
    a["parts"]["budget"] = json!({"block": "authority", "kind": "budget", "per_run_usd": 0.1});
    a["links"]
        .as_array_mut()
        .unwrap()
        .push(json!({ "from": "budget", "to": "gateway", "carries": "grant" }));
    let r = run(&a, "worker", false);
    assert_eq!(part_kpi(&r, "worker", "runs_capped"), Some(1.0));
    assert_eq!(part_kpi(&r, "worker", "turns"), Some(3.0));
    // The smaller of two caps holds.
    a["parts"]["worker"]["max_cost"] = json!(0.05);
    let r = run(&a, "worker", false);
    assert_eq!(part_kpi(&r, "worker", "turns"), Some(2.0));
    // A budget that grants nothing on the run's way caps nothing.
    let mut b = yaml(ARCH);
    b["parts"]["budget"] = json!({"block": "authority", "kind": "budget", "per_run_usd": 0.1});
    let r = run(&b, "worker", false);
    assert_eq!(r.kpis["tasks_done"], 1.0);
    assert!(!r.kpis.contains_key("runs_capped"));
    // A grant that is no budget caps nothing either.
    let mut g = yaml(ARCH);
    g["parts"]["grants"] = json!({"block": "authority", "kind": "permissions"});
    g["links"]
        .as_array_mut()
        .unwrap()
        .push(json!({ "from": "grants", "to": "worker", "carries": "grant" }));
    let r = run(&g, "worker", false);
    assert!(!r.kpis.contains_key("runs_capped"));
}

#[test]
fn a_capped_run_is_logged_as_a_run_that_ended() {
    let mut a = yaml(ARCH);
    a["parts"]["worker"]["max_cost"] = json!(0.2);
    let r = run(&a, "worker", true);
    let capped: Vec<_> = r
        .timeline
        .iter()
        .filter(|s| s.kind == "run_capped")
        .collect();
    assert_eq!(capped.len(), 1, "{:?}", r.timeline);
    assert_eq!(capped[0].part, "worker");
    let events = log(&a, &r.timeline).unwrap();
    assert!(
        events.iter().any(|e| e.event == "agentic.work.RunEnded"),
        "{events:?}"
    );
}

#[test]
fn the_caps_are_settings_the_check_types() {
    let mut a = yaml(ARCH);
    a["parts"]["worker"]["max_cost"] = json!(3);
    a["parts"]["host"] = json!({"block": "runtime", "per_run_usd": 150});
    a["parts"]["budget"] = json!({"block": "authority", "kind": "budget", "per_run_usd": 150});
    let refusals = |a: &Value| -> Vec<(String, String)> {
        check(a)
            .into_iter()
            .filter(|r| r.rule().starts_with("setting_"))
            .map(|r| (r.rule().to_string(), r.to_string()))
            .collect()
    };
    assert_eq!(refusals(&a), Vec::new());
    a["parts"]["worker"]["max_cost"] = json!(-1);
    a["parts"]["host"]["per_run_usd"] = json!("lots");
    let got = refusals(&a);
    assert_eq!(got.len(), 2, "{got:?}");
    assert!(
        got.iter().all(|(rule, line)| rule == "setting_invalid"
            && line.contains("a number of at least 0 (USD)"))
    );
}

#[test]
fn an_agents_max_cost_narrows_its_harness_session() {
    let mut a = yaml(ARCH);
    a["parts"]["worker"]["max_cost"] = json!(3);
    let ports = PortsFile::load(&super::common::repo_root().join("blocks/ports.json")).unwrap();
    let c = derive::derive(&a, &ports).unwrap();
    let session = c
        .ports
        .iter()
        .find(|p| p.port == "harness.session" && p.part == "worker")
        .unwrap();
    assert_eq!(session.settings["max_cost"], json!(3));
}

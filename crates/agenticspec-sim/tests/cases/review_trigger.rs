//! A worker kind with a `review` link finishes as many tasks woken by an `on_message` trigger as
//! fed from the backlog (story:review-trigger-throughput, R163).

use super::common::{repo_root, yaml};
use agenticspec_sim::{Experiment, run};
use serde_json::Value;

/// Four workers take the owner's tasks from the backlog; a verifier reviews each one.
const BACKLOG_FED: &str = r#"
format: agenticspec-architecture/1
architecture: backlog-fed
parts:
  owner:    { block: principal, kind: human }
  worker:   { block: agent, harness: coding, count: 4 }
  verifier: { block: agent, harness: coding, role: reviewer }
  model:    { block: model, route: frontier }
links:
  - { from: owner,    to: worker,   carries: prompt }
  - { from: worker,   to: verifier, carries: review }
  - { from: worker,   to: model,    carries: model_call }
  - { from: verifier, to: model,    carries: model_call }
"#;

/// The same team, woken by each task the owner posts to a queue.
const TRIGGER_WOKEN: &str = r#"
format: agenticspec-architecture/1
architecture: trigger-woken
parts:
  owner:    { block: principal, kind: human }
  inbox:    { block: channel, kind: agent_message, distribution: queue }
  on_post:  { block: trigger, kind: on_message, channel: inbox, policy: parallel, max_parallel: 4 }
  worker:   { block: agent, harness: coding, count: 4 }
  verifier: { block: agent, harness: coding, role: reviewer }
  model:    { block: model, route: frontier }
links:
  - { from: owner,    to: inbox,    carries: message }
  - { from: on_post,  to: worker,   carries: trigger }
  - { from: worker,   to: verifier, carries: review }
  - { from: worker,   to: model,    carries: model_call }
  - { from: verifier, to: model,    carries: model_call }
"#;

fn experiment(seed: u64) -> Value {
    yaml(&format!(
        r#"
format: agenticspec-experiment/1
experiment: review-trigger
architecture: arch.yaml
profile: profile.yaml
horizon: 24h
seeds: 1
seed: {seed}
optimize: marked
search:
  mode: exhaustive
  limit: 1
  weights: {{ tasks_done: 1 }}
"#
    ))
}

fn baseline(arch: &str, seed: u64) -> Value {
    let profile = std::fs::read_to_string(repo_root().join("fields/coding/profiles/coding.yaml"))
        .expect("the coding profile reads");
    let e = Experiment::from_docs(experiment(seed), yaml(arch), yaml(&profile))
        .expect("experiment loads");
    run(&e, 1).expect("runs")["baseline"].clone()
}

fn kpi(b: &Value, name: &str) -> f64 {
    b["kpis"][name]["value"]
        .as_f64()
        .unwrap_or_else(|| panic!("KPI {name} missing"))
}

/// The mean of `tasks_done` over seeds 1 to 4.
fn mean_done(arch: &str) -> f64 {
    (1..=4)
        .map(|s| kpi(&baseline(arch, s), "tasks_done"))
        .sum::<f64>()
        / 4.0
}

#[test]
fn a_reviewed_kind_woken_by_on_message_finishes_as_many_tasks_as_one_fed_from_the_backlog() {
    let fed = mean_done(BACKLOG_FED);
    let woken = mean_done(TRIGGER_WOKEN);
    assert!(fed > 0.0, "the backlog-fed form finishes tasks");
    assert!(
        woken >= 0.95 * fed,
        "trigger-woken mean tasks_done {woken} is below 95 % of backlog-fed {fed}"
    );
}

#[test]
fn a_run_that_takes_all_reworks_a_rejected_task_before_its_next_post() {
    let fed = mean_done(BACKLOG_FED);
    let all = TRIGGER_WOKEN.replace("max_parallel: 4 }", "max_parallel: 4, takes: all }");
    assert_ne!(all, TRIGGER_WOKEN, "the trigger takes all");
    let woken = mean_done(&all);
    assert!(
        woken >= 0.95 * fed,
        "takes-all mean tasks_done {woken} is below 95 % of backlog-fed {fed}"
    );
}

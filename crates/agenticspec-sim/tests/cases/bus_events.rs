//! Events over an event bus in the simulator (R135): an event a part emits onto a link to a
//! channel of kind `event` is delivered to every `on_event` trigger whose `source` is that bus,
//! after the bus's `delivery_delay` (default 0), and the firing is in the run's list of events.

use super::common::{PROFILE, yaml};
use agenticspec_sim::check::check;
use agenticspec_sim::marked::resolve;
use agenticspec_sim::profile::Profile;
use agenticspec_sim::sim::{Model, RunOut, simulate};
use serde_json::{Value, json};

/// The worker emits onto the bus; the trigger listens on the bus and wakes a notifier runtime.
pub(super) const BUS: &str = r#"
format: agenticspec-architecture/1
architecture: bus-events
parts:
  owner:    { block: principal, kind: human }
  worker:   { block: agent, count: 2 }
  bus:      { block: channel, kind: event, distribution: topic }
  on_done:  { block: trigger, kind: on_event, event_name: agentic.work.TaskCompleted, source: bus, policy: parallel, max_parallel: 4, task_template: notice }
  notifier: { block: runtime, role: notify, count: 4 }
  model:    { block: model, route: frontier }
links:
  - { from: owner,   to: worker,   carries: prompt }
  - { from: worker,  to: bus,      carries: event }
  - { from: on_done, to: notifier, carries: trigger }
  - { from: worker,  to: model,    carries: model_call }
"#;

const HORIZON: f64 = 8.0 * 3600.0;

fn run(arch: &Value) -> RunOut {
    let mut p = yaml(PROFILE);
    p["roles"]["notify"] = json!({ "task_turns": 1, "turn_seconds": 5 });
    let profile = Profile::parse(&p).unwrap();
    let built = resolve(arch, &serde_json::Map::new()).unwrap();
    let model = Model::build(&built, &profile, HORIZON, &[], &[]).unwrap();
    simulate(&model, 11, true)
}

/// The times of the events of `kind` at `part`, in order.
fn times(out: &RunOut, part: &str, kind: &str) -> Vec<f64> {
    out.timeline
        .iter()
        .filter(|s| s.part == part && s.kind == kind)
        .map(|s| s.t)
        .collect()
}

fn per_part(out: &RunOut, part: &str, name: &str) -> f64 {
    out.per_part[part][name]
}

#[test]
fn an_on_event_trigger_on_a_bus_fires_once_per_event_emitted_onto_it() {
    let arch = yaml(BUS);
    let refusals: Vec<String> = check(&arch).iter().map(|r| r.to_string()).collect();
    assert!(refusals.is_empty(), "{refusals:?}");
    let out = run(&arch);
    let done = times(&out, "worker", "task_done");
    assert!(!done.is_empty(), "the worker ships tasks");
    assert_eq!(per_part(&out, "on_done", "firings"), done.len() as f64);
    // Delivered at the instant of the event: the delay is 0 by default.
    assert_eq!(times(&out, "on_done", "trigger_fired"), done);
    assert!(per_part(&out, "notifier", "tasks_started") > 0.0);
}

#[test]
fn a_bus_delivers_after_its_delivery_delay() {
    let mut arch = yaml(BUS);
    arch["parts"]["bus"]["delivery_delay"] = json!("10m");
    let refusals: Vec<String> = check(&arch).iter().map(|r| r.to_string()).collect();
    assert!(refusals.is_empty(), "{refusals:?}");
    let out = run(&arch);
    let late: Vec<f64> = times(&out, "worker", "task_done")
        .into_iter()
        .map(|t| t + 600.0)
        .filter(|t| *t < HORIZON)
        .collect();
    assert!(!late.is_empty());
    assert_eq!(times(&out, "on_done", "trigger_fired"), late);
}

#[test]
fn a_bus_delivers_only_what_a_part_emits_onto_it() {
    let mut arch = yaml(BUS);
    arch["links"]
        .as_array_mut()
        .unwrap()
        .retain(|l| l["carries"] != "event");
    let out = run(&arch);
    assert!(per_part(&out, "worker", "tasks_done") > 0.0);
    assert_eq!(per_part(&out, "on_done", "firings"), 0.0);
}

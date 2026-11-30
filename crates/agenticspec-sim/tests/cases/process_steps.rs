//! A runtime follows a process (R155): its runs take the process's steps, some of them program
//! steps (no model call), some agent steps (a turn with a model call) and some person steps (a
//! question to the part its `question` link reaches).

use super::common::{PROFILE, yaml};
use super::fidelity::PROCESS;
use agenticspec_sim::check::check;
use agenticspec_sim::{Experiment, run};
use serde_json::{Value, json};

const EXPERIMENT: &str = r#"
format: agenticspec-experiment/1
experiment: process-steps
architecture: follows.yaml
profile: follows-profile.yaml
horizon: 4h
seeds: 2
seed: 7
optimize: marked
search:
  mode: exhaustive
  limit: 4
  weights: { tasks_done: 1 }
"#;

/// A daemon woken every hour runs a protocol of 2 program steps, 1 agent step and 1 person step.
const FOLLOWS: &str = r#"
format: agenticspec-architecture/1
architecture: follows
parts:
  owner:    { block: principal, kind: human }
  hourly:   { block: schedule, every: 1h }
  wake:     { block: trigger, kind: on_schedule, schedule: hourly, policy: skip, max_parallel: 1, task_template: sweep }
  daemon:   { block: runtime, role: notify, process: protocol }
  protocol: { block: process, steps: 4, agent_steps: 1, person_steps: 1 }
  model:    { block: model, route: frontier }
links:
  - { from: wake,   to: daemon, carries: trigger }
  - { from: daemon, to: model,  carries: model_call }
  - { from: daemon, to: owner,  carries: question }
"#;

/// The common profile with a role that names no step chain setting, and an owner who answers
/// in 60 s and is never away.
fn profile() -> Value {
    let mut p = yaml(PROFILE);
    p["roles"]["notify"] = json!({ "task_turns": 1, "turn_seconds": 5 });
    p["principals"]["human"] = json!({ "answer_seconds": 60 });
    p
}

fn try_base(arch: &Value, profile: &Value) -> Result<Value, String> {
    let e = Experiment::from_docs(yaml(EXPERIMENT), arch.clone(), profile.clone())?;
    Ok(run(&e, 2)?["baseline"].clone())
}

fn base(arch: &Value) -> Value {
    try_base(arch, &profile()).unwrap()
}

fn part(b: &Value, part: &str, name: &str) -> f64 {
    b["per_part"][part][name]["value"]
        .as_f64()
        .unwrap_or_else(|| panic!("{part}.{name} missing in {}", b["per_part"][part]))
}

fn refused(a: &Value) -> Vec<(String, String)> {
    check(a)
        .iter()
        .map(|r| (r.rule().to_string(), r.part().to_string()))
        .collect()
}

fn follows() -> Value {
    yaml(FOLLOWS)
}

#[test]
fn a_runtime_that_follows_a_process_runs_its_program_agent_and_person_steps() {
    let a = follows();
    let refusals: Vec<String> = check(&a).iter().map(|r| r.to_string()).collect();
    assert!(refusals.is_empty(), "{refusals:?}");
    let b = base(&a);
    let runs = part(&b, "daemon", "tasks_started");
    assert!(runs > 0.0, "the schedule starts runs of the daemon");
    assert_eq!(runs, part(&b, "daemon", "tasks_done"), "every run ends");
    assert_eq!(part(&b, "daemon", "program_steps"), 2.0 * runs);
    assert_eq!(part(&b, "daemon", "model_calls"), runs);
    assert_eq!(part(&b, "model", "calls"), runs);
    assert_eq!(part(&b, "daemon", "person_steps"), runs);
    assert_eq!(
        part(&b, "daemon", "run_steps"),
        3.0 * runs,
        "program and agent steps take a turn"
    );
}

#[test]
fn a_runtime_that_follows_no_process_runs_the_turns_of_its_role() {
    let mut a = follows();
    a["parts"]["daemon"]
        .as_object_mut()
        .unwrap()
        .remove("process");
    let b = base(&a);
    let runs = part(&b, "daemon", "tasks_started");
    assert!(runs > 0.0);
    assert_eq!(
        part(&b, "daemon", "run_steps"),
        runs,
        "task_turns of notify"
    );
    assert!(
        b["per_part"]["daemon"]["program_steps"].is_null(),
        "{}",
        b["per_part"]["daemon"]
    );
}

#[test]
fn a_process_setting_that_names_no_process_part_is_refused() {
    let mut a = follows();
    a["parts"]["daemon"]["process"] = json!("model");
    // Nothing reaches the process part now: no runtime follows it.
    assert_eq!(
        refused(&a),
        vec![
            ("setting_invalid".to_string(), "daemon".to_string()),
            ("unreachable_parts".to_string(), "protocol".to_string())
        ]
    );
    let err = try_base(&a, &profile()).unwrap_err();
    assert!(err.contains("daemon") && err.contains("model"), "{err}");
}

#[test]
fn more_agent_and_person_steps_than_steps_are_refused() {
    let mut a = follows();
    a["parts"]["protocol"]["agent_steps"] = json!(3);
    a["parts"]["protocol"]["person_steps"] = json!(2);
    assert_eq!(
        refused(&a),
        vec![("setting_invalid".to_string(), "protocol".to_string())]
    );
}

#[test]
fn person_steps_without_a_question_link_are_refused_by_the_run() {
    let mut a = follows();
    a["links"]
        .as_array_mut()
        .unwrap()
        .retain(|l| l["carries"] != "question");
    let err = try_base(&a, &profile()).unwrap_err();
    assert!(err.contains("daemon") && err.contains("protocol"), "{err}");
}

#[test]
fn a_process_part_without_step_kinds_reports_no_program_steps() {
    let b = base(&yaml(PROCESS));
    let runs = part(&b, "release", "tasks_started");
    assert!(runs > 0.0);
    assert_eq!(part(&b, "release", "program_steps"), 0.0);
    assert_eq!(part(&b, "release", "run_steps"), 2.0 * runs);
}

#[test]
fn person_steps_alone_leave_the_other_steps_program_steps() {
    let mut a = follows();
    a["parts"]["protocol"] = json!({ "block": "process", "steps": 4, "person_steps": 1 });
    let b = base(&a);
    let runs = part(&b, "daemon", "tasks_started");
    assert!(runs > 0.0);
    assert_eq!(part(&b, "daemon", "program_steps"), 3.0 * runs);
    assert_eq!(part(&b, "daemon", "model_calls"), 0.0);
    assert_eq!(part(&b, "daemon", "person_steps"), runs);
    assert_eq!(part(&b, "daemon", "run_steps"), 3.0 * runs);
}

#[test]
fn a_defaulted_person_step_reworks_the_agent_steps_only() {
    let mut p = profile();
    p["roles"]["notify"]["default_wrong"] = json!(1);
    p["roles"]["notify"]["rework_share"] = json!(1);
    let mut a = follows();
    a["policies"] = json!({ "question_default_after": "1s" });
    let b = try_base(&a, &p).unwrap();
    let runs = part(&b, "daemon", "tasks_started");
    assert!(runs > 0.0);
    assert_eq!(part(&b, "daemon", "wrong_assumptions"), runs);
    assert_eq!(part(&b, "daemon", "rework_turns"), runs);
    assert_eq!(part(&b, "daemon", "model_calls"), 2.0 * runs);
    assert_eq!(part(&b, "daemon", "run_steps"), 4.0 * runs);
    assert_eq!(part(&b, "daemon", "program_steps"), 2.0 * runs);

    a["parts"]["protocol"] = json!({ "block": "process", "steps": 4, "person_steps": 1 });
    let b = try_base(&a, &p).unwrap();
    let runs = part(&b, "daemon", "tasks_started");
    assert!(runs > 0.0);
    assert_eq!(part(&b, "daemon", "wrong_assumptions"), runs);
    assert_eq!(part(&b, "daemon", "rework_turns"), 0.0);
    assert_eq!(part(&b, "daemon", "model_calls"), 0.0);
}

#[test]
fn a_process_without_step_kinds_gives_a_runtime_its_steps_as_turns() {
    let mut a = follows();
    a["parts"]["protocol"] = json!({ "block": "process", "steps": 4 });
    let refusals: Vec<String> = check(&a).iter().map(|r| r.to_string()).collect();
    assert!(refusals.is_empty(), "{refusals:?}");
    let b = base(&a);
    let runs = part(&b, "daemon", "tasks_started");
    assert!(runs > 0.0);
    assert_eq!(part(&b, "daemon", "program_steps"), 0.0);
    assert_eq!(
        part(&b, "daemon", "run_steps"),
        4.0 * runs,
        "the process's steps"
    );
    assert_eq!(part(&b, "daemon", "model_calls"), 4.0 * runs);
    assert_eq!(part(&b, "daemon", "person_steps"), 0.0);
}

#[test]
fn a_process_part_given_runs_takes_its_own_step_kinds() {
    let mut a = yaml(PROCESS);
    a["parts"]["release"] =
        json!({ "block": "process", "steps": 3, "agent_steps": 1, "role": "notify", "count": 4 });
    a["links"]
        .as_array_mut()
        .unwrap()
        .push(json!({ "from": "release", "to": "model", "carries": "model_call" }));
    let p = {
        let mut p = profile();
        // The workers of PROCESS take the common profile's coding role; its owner is the one of
        // the common profile.
        p["principals"]["human"] = yaml(PROFILE)["principals"]["human"].clone();
        p
    };
    let b = try_base(&a, &p).unwrap();
    let runs = part(&b, "release", "tasks_started");
    assert!(runs > 0.0);
    assert_eq!(part(&b, "release", "program_steps"), 2.0 * runs);
    assert_eq!(part(&b, "release", "model_calls"), runs);
    assert_eq!(part(&b, "release", "run_steps"), 3.0 * runs);
}

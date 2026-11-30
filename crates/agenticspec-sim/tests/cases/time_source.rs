//! A time source (R166): a part a runtime reads over a `read` link for the current time of its
//! run, never a source of runs. A run started by another trigger records the time it read
//! (`time_read` on `agentic.work.RunStarted`), and the check refuses a trigger link that starts at
//! a time source. The documents of the acceptance are files beside this one, also run through the
//! command line (`crates/agenticspec/tests/sim/mod.rs`).

use super::common::{PROFILE, repo_root, scratch, yaml};
use agenticspec_sim::check::check;
use agenticspec_sim::cli;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

/// The message of a trigger link from a time source.
const HINT: &str = "a time source is read over a read link, not a trigger source; use an `on_schedule` trigger for timed starts";

fn fixture(name: &str) -> PathBuf {
    repo_root().join(format!(
        "crates/agenticspec-sim/tests/cases/time_source/{name}.yaml"
    ))
}

fn doc(name: &str) -> Value {
    yaml(&std::fs::read_to_string(fixture(name)).expect("fixture reads"))
}

/// `sim check --json` with the default ports file and KPI catalogue.
fn check_json(path: &Path) -> cli::Checked {
    cli::check_json(&cli::CheckOptions {
        architecture: path,
        ports: None,
        kpis: Some(&repo_root().join("kpis/catalogue.yaml")),
    })
    .expect("sim check --json reads the document")
}

/// The lines of the event log `sim run --events` writes for architecture `a` over 8 hours.
fn logged(name: &str, a: &Value) -> Vec<Value> {
    let dir = scratch(&format!("time-source-{name}"));
    let mut profile = yaml(PROFILE);
    profile["roles"]["notify"] = json!({ "task_turns": 1, "turn_seconds": 5 });
    std::fs::write(dir.join("arch.yaml"), serde_json::to_string(a).unwrap()).unwrap();
    std::fs::write(
        dir.join("profile.yaml"),
        serde_json::to_string(&profile).unwrap(),
    )
    .unwrap();
    std::fs::write(
        dir.join("exp.yaml"),
        "format: agenticspec-experiment/1\nexperiment: time-source\narchitecture: arch.yaml\nprofile: profile.yaml\nhorizon: 8h\nseeds: 1\nseed: 11\noptimize: marked\nsearch:\n  mode: exhaustive\n  limit: 1\n  weights: { tasks_done: 1 }\n",
    )
    .unwrap();
    let answer = cli::run(
        &dir.join("exp.yaml"),
        &dir.join("out"),
        Some(1),
        true,
        &mut Vec::new(),
    )
    .unwrap_or_else(|e| panic!("sim run --events refused: {e:?}"));
    let text = std::fs::read_to_string(dir.join("out/events.jsonl")).unwrap();
    let lines: Vec<Value> = text
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(answer["events"].as_u64(), Some(lines.len() as u64));
    lines
}

fn lines_of<'a>(log: &'a [Value], event: &str, part: &str) -> Vec<&'a Value> {
    log.iter()
        .filter(|l| l["event"] == event && l["part"] == part)
        .collect()
}

const RUN_STARTED: &str = "agentic.work.RunStarted";

#[test]
fn a_runtime_that_reads_a_time_source_starts_one_run_per_event_not_per_tick() {
    let log = logged("runs", &doc("accepted"));
    // The events sent: each task the worker ships goes onto the bus and wakes the notifier.
    let sent = lines_of(&log, "agentic.work.TaskCompleted", "worker").len();
    assert!(sent > 0, "the worker ships tasks");
    let notifier = lines_of(&log, RUN_STARTED, "notifier").len();
    assert_eq!(notifier, sent, "one run of the notifier per event sent");
    // No reviewer and no rework: every other start is a run of the worker.
    let worker = lines_of(&log, RUN_STARTED, "worker").len();
    let all = log.iter().filter(|l| l["event"] == RUN_STARTED).count();
    assert_eq!(all, worker + sent);
    // A clock of one second ticks 28,800 times in 8 hours and wakes nothing.
    assert!(all < 28_800 / 100, "{all} runs");
    assert!(
        log.iter().all(|l| l["part"] != "clock"),
        "the time source writes no event"
    );
}

#[test]
fn each_run_of_a_runtime_that_reads_a_time_source_carries_the_time_it_read() {
    let log = logged("time-read", &doc("accepted"));
    let starts = lines_of(&log, RUN_STARTED, "notifier");
    assert!(!starts.is_empty());
    for l in starts {
        assert!(l["payload"]["run_id"].is_string(), "{l}");
        assert_eq!(l["payload"]["time_read"], l["t_seconds"], "{l}");
    }
    // The field is declared on the event in the work block.
    let work = yaml(&std::fs::read_to_string(repo_root().join("blocks/5-work/work.yaml")).unwrap());
    let started = work["events"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["name"] == RUN_STARTED)
        .expect("the work block declares RunStarted");
    assert!(
        started["fields"]
            .as_array()
            .unwrap()
            .iter()
            .any(|f| f["name"] == "time_read" && f["type"] == "Optional<Timestamp>"),
        "{started}"
    );
    // The worker reads no time source and writes no `time_read`.
    let worker = lines_of(&log, RUN_STARTED, "worker");
    assert!(!worker.is_empty());
    for l in worker {
        assert!(l["payload"].get("time_read").is_none(), "{l}");
    }
}

#[test]
fn a_runtime_without_a_read_link_to_a_time_source_writes_no_time_read() {
    let mut a = doc("accepted");
    a["links"]
        .as_array_mut()
        .unwrap()
        .retain(|l| l["carries"] != "read");
    let log = logged("unread", &a);
    let starts = lines_of(&log, RUN_STARTED, "notifier");
    assert!(!starts.is_empty());
    for l in starts {
        assert!(l["payload"].get("time_read").is_none(), "{l}");
    }
}

#[test]
fn sim_check_accepts_a_read_link_to_a_time_source() {
    let refusals: Vec<String> = check(&doc("accepted"))
        .iter()
        .map(|r| r.to_string())
        .collect();
    assert!(refusals.is_empty(), "{refusals:?}");
    let checked = check_json(&fixture("accepted"));
    assert_eq!(checked.refusal, None);
    assert_eq!(checked.document["valid"], true);
    assert_eq!(checked.document["violations"], json!([]));
}

#[test]
fn sim_check_refuses_a_trigger_link_from_a_time_source_with_the_hint() {
    let checked = check_json(&fixture("trigger-from-clock"));
    assert!(checked.refusal.is_some(), "sim check exits 1");
    assert_eq!(checked.document["valid"], false);
    assert_eq!(
        checked.document["violations"],
        json!([{
            "rule": "trigger_source_not_trigger",
            "gate": true,
            "subject": "clock->notifier:trigger",
            "part": "clock",
            "link": 1,
            "message": format!("link 1 carries trigger from `clock`: {HINT}")
        }])
    );
}

#[test]
fn a_trigger_link_from_any_other_part_keeps_the_general_message() {
    let mut a = doc("trigger-from-clock");
    a["parts"]["clock"] = json!({ "block": "agent" });
    let messages: Vec<String> = check(&a)
        .iter()
        .filter(|r| r.rule() == "trigger_source_not_trigger")
        .map(|r| r.to_string())
        .collect();
    assert_eq!(messages.len(), 1, "{messages:?}");
    assert!(!messages[0].contains("time source"), "{messages:?}");
}

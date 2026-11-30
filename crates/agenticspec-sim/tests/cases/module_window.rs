//! A nested module that works only in windows of the run (`active`) and hands its tasks back to a
//! part of the architecture that nests it (`handback`) while it is off.

use super::common::{PROFILE, scratch, yaml};
use agenticspec_sim::nest;
use agenticspec_sim::{Experiment, cli, run};
use serde_json::{Value, json};
use std::path::PathBuf;

/// One team: a lead that takes tasks from the backlog and orders a helper.
const CREW: &str = r#"
format: agenticspec-architecture/1
architecture: crew
parts:
  lead:   { block: agent, harness: coding }
  helper: { block: agent, harness: coding, count: 2 }
  model:  { block: model, route: frontier }
links:
  - { from: lead, to: helper, carries: order }
  - { from: lead, to: model, carries: model_call }
  - { from: helper, to: model, carries: model_call }
border: [lead]
"#;

/// Two copies of the team; `WINDOW` is where `alpha`'s window and hand-back go.
const SHIFT: &str = r#"
format: agenticspec-architecture/1
architecture: shift
parts:
  owner: { block: principal, kind: human }
  alpha: { block: architecture, ref: crew.yaml, digest: DIGESTWINDOW }
  beta:  { block: architecture, ref: crew.yaml, digest: DIGEST }
links:
  - { from: owner, to: alpha.lead, carries: prompt }
  - { from: owner, to: beta.lead, carries: prompt }
"#;

const EXPERIMENT: &str = r#"
format: agenticspec-experiment/1
experiment: shift
architecture: shift.yaml
profile: profile.yaml
horizon: 12h
seeds: 1
seed: 5
search:
  mode: fit
  budget: 1
  weights:
    tasks_done: 1
"#;

/// `alpha` off from hour 4 to hour 8, its tasks handed back to `beta.lead`.
const OFF_4_TO_8: &str = ", active: [{ until: 4h }, { from: 8h }], handback: beta.lead";

/// Writes the team, the shift with `window` on `alpha`, a profile under more load than the two
/// teams take, and the experiment; returns the experiment's path.
fn shift(name: &str, window: &str) -> PathBuf {
    let dir = scratch(&format!("module-window-{name}"));
    std::fs::write(dir.join("crew.yaml"), CREW).unwrap();
    let d = nest::digest(&yaml(CREW));
    let outer = SHIFT
        .replace("DIGESTWINDOW", &format!("{d}{window}"))
        .replace("DIGEST", &d);
    std::fs::write(dir.join("shift.yaml"), outer).unwrap();
    let profile = PROFILE.replace("tasks_per_hour: 4", "tasks_per_hour: 30");
    assert_ne!(profile, PROFILE);
    std::fs::write(dir.join("profile.yaml"), profile).unwrap();
    std::fs::write(dir.join("experiment.yaml"), EXPERIMENT).unwrap();
    dir.join("experiment.yaml")
}

fn kpi(result: &Value, name: &str) -> Option<f64> {
    result["baseline"]["kpis"][name]["value"].as_f64()
}

#[test]
fn a_module_off_from_hour_4_to_8_hands_its_tasks_back_and_loses_none() {
    let e = Experiment::load(&shift("off", OFF_4_TO_8)).unwrap();
    let result = run(&e, 1).unwrap();
    let arrived = kpi(&result, "tasks_arrived").unwrap();
    let done = kpi(&result, "tasks_done").unwrap();
    let open = kpi(&result, "tasks_open").expect("a run with a module window counts open tasks");
    let handed = kpi(&result, "handed_back").expect("a run with a module window counts hand-backs");
    assert!(
        arrived > 0.0 && done > 0.0,
        "{}",
        result["baseline"]["kpis"]
    );
    assert_eq!(arrived, done + open, "a task was lost");
    assert!(handed > 0.0, "{}", result["baseline"]["kpis"]);
    // The hand-back part counts what it was handed.
    assert_eq!(
        result["baseline"]["per_part"]["beta.lead"]["handed_back"]["value"].as_f64(),
        Some(handed)
    );

    // While it is off, the module takes no task; before and after, it does; the other team works
    // through the window.
    let shown = e.baseline_shown().unwrap();
    let started = |prefix: &str, from: f64, until: f64| {
        shown
            .run
            .timeline
            .iter()
            .filter(|s| s.kind == "task_started" && s.part.starts_with(prefix))
            .filter(|s| s.t >= from && s.t < until)
            .count()
    };
    let h = 3600.0;
    assert_eq!(started("alpha.", 4.0 * h, 8.0 * h), 0);
    assert!(started("alpha.", 0.0, 4.0 * h) > 0);
    assert!(
        started("alpha.", 8.0 * h, 12.0 * h) > 0,
        "on again after hour 8"
    );
    assert!(started("beta.", 4.0 * h, 8.0 * h) > 0);
    assert_eq!(shown.run.kpis["handed_back"], handed);
}

#[test]
fn a_run_without_a_module_window_reports_no_hand_back() {
    let e = Experiment::load(&shift("always", "")).unwrap();
    let result = run(&e, 1).unwrap();
    assert!(kpi(&result, "tasks_done").unwrap() > 0.0);
    for name in ["handed_back", "tasks_open"] {
        assert_eq!(kpi(&result, name), None, "{name} without a window");
    }
}

/// `sim check` of the shift with `window` on `alpha`: the refusal's text, or the accepted output.
fn checked(name: &str, window: &str) -> Result<Value, String> {
    let exp = shift(name, window);
    cli::check(&exp.with_file_name("shift.yaml")).map_err(|r| {
        assert_eq!(r.code, "architecture_refused", "{}", r.detail);
        r.detail
    })
}

#[test]
fn sim_check_refuses_a_hand_back_part_not_on_the_outer_architecture() {
    for (name, handback) in [("nobody", "nobody"), ("itself", "alpha.lead")] {
        let window = format!(", active: {{ from: 8h }}, handback: {handback}");
        let detail = checked(name, &window).unwrap_err();
        assert!(
            detail.contains("setting_invalid: part `alpha`: setting `handback`"),
            "{handback}: {detail}"
        );
        assert!(detail.contains("outside `alpha`"), "{handback}: {detail}");
    }
    // An inner part of another module is addressed only through its border.
    let detail = checked(
        "off-border",
        ", active: { from: 8h }, handback: beta.helper",
    )
    .unwrap_err();
    assert!(
        detail.contains("nested_not_in_border: part `beta.helper`"),
        "{detail}"
    );
    // A border part of another module, or a part of the outer document, is accepted, and the
    // check lists the window with the nested architecture.
    let out = checked("accepted", OFF_4_TO_8).unwrap();
    assert_eq!(out["nested"][0]["part"], "alpha");
    assert_eq!(
        out["nested"][0]["active"],
        json!([{ "until": "4h" }, { "from": "8h" }])
    );
    assert_eq!(out["nested"][0]["handback"], "beta.lead");
    assert!(out["nested"][1].get("active").is_none(), "{out}");
    checked("to-owner", ", active: { until: 4h }, handback: owner").unwrap();
}

#[test]
fn a_window_needs_a_hand_back_and_runs_forward() {
    for (name, window, setting) in [
        ("no-handback", ", active: { from: 8h }", "active"),
        ("no-window", ", handback: beta.lead", "handback"),
        (
            "backward",
            ", active: { from: 8h, until: 4h }, handback: beta.lead",
            "active",
        ),
        (
            "unknown-key",
            ", active: { from: 8h, to: 9h }, handback: beta.lead",
            "active",
        ),
        ("empty-list", ", active: [], handback: beta.lead", "active"),
    ] {
        let detail = checked(name, window).unwrap_err();
        assert!(
            detail.contains(&format!(
                "setting_invalid: part `alpha`: setting `{setting}`"
            )),
            "{name}: {detail}"
        );
    }
}

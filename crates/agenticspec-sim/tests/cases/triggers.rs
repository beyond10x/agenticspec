//! `agenticspec sim triggers --dry-run`: the firings each trigger of an architecture would make
//! over the generated inputs of the run's window, listed with their subject, reaction and target,
//! and none of them started.

use super::common::{scratch, yaml};
use super::swarm::{SCHEDULED, SHARED};
use agenticspec_sim::cli::{self, TriggersOptions};
use agenticspec_sim::marked::resolve;
use agenticspec_sim::profile::Profile;
use agenticspec_sim::sim::{Model, simulate};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

/// An architecture and a profile written to a scratch directory, the profile's load set.
fn files(name: &str, arch: &str, tasks_per_hour: u32) -> (PathBuf, PathBuf) {
    let dir = scratch(&format!("triggers-{name}"));
    let mut profile = super::swarm::profile();
    profile["load"] = json!({ "tasks_per_hour": tasks_per_hour });
    let (a, p) = (dir.join("arch.yaml"), dir.join("profile.yaml"));
    std::fs::write(&a, arch).unwrap();
    std::fs::write(&p, serde_json::to_string(&profile).unwrap()).unwrap();
    (a, p)
}

fn dry_run(arch: &Path, profile: &Path, horizon: &str) -> Value {
    cli::triggers(&TriggersOptions {
        architecture: arch,
        profile,
        seed: Some(1),
        horizon: Some(horizon),
        dry_run: true,
    })
    .unwrap()
}

fn firings_of<'a>(answer: &'a Value, trigger: &str) -> Vec<&'a Value> {
    answer["firings"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|f| f["trigger"] == trigger)
        .collect()
}

#[test]
fn a_dry_run_lists_each_tick_of_the_window_with_its_target_and_starts_none() {
    let (arch, profile) = files("scheduled", SCHEDULED, 0);
    let answer = dry_run(&arch, &profile, "4h");
    assert_eq!(answer["architecture"], "scheduled");
    assert_eq!(answer["horizon_seconds"], 14400);
    let firings = firings_of(&answer, "wake");
    let at: Vec<&Value> = firings.iter().map(|f| &f["at_seconds"]).collect();
    assert_eq!(at, [&json!(0), &json!(3600), &json!(7200), &json!(10800)]);
    for (n, f) in firings.iter().enumerate() {
        assert_eq!(f["subject"], format!("tick {} of hourly", n + 1));
        assert_eq!(f["reaction"], "wake");
        assert_eq!(f["targets"], json!(["sweeper"]));
    }
    assert_eq!(
        answer["triggers"],
        json!([{
            "trigger": "wake", "source": "hourly", "reaction": "wake",
            "targets": ["sweeper"], "firings": 4, "started": 0
        }])
    );
    assert_eq!(answer["started"], 0);
}

#[test]
fn a_dry_run_lists_one_firing_per_post_while_a_real_run_starts_them() {
    let (arch, profile) = files("shared", SHARED, 6);
    let answer = dry_run(&arch, &profile, "4h");
    let firings = firings_of(&answer, "on_post");
    assert!(firings.len() >= 2, "{answer}");
    for (n, f) in firings.iter().enumerate() {
        assert_eq!(f["subject"], format!("post {n} on inbox"));
        assert_eq!(f["targets"], json!(["team"]));
    }
    assert_eq!(answer["started"], 0);

    // The same model and seed run for real start runs for the firings.
    let built = resolve(&yaml(SHARED), &serde_json::Map::new()).unwrap();
    let mut p = super::swarm::profile();
    p["load"] = json!({ "tasks_per_hour": 6 });
    let model = Model::build(&built, &Profile::parse(&p).unwrap(), 14400.0, &[], &[]).unwrap();
    let real = simulate(&model, 1, false);
    assert!(real.per_part["on_post"]["firings_started"] > 0.0);
    let dry = simulate(&model.dry_run(), 1, false);
    assert_eq!(dry.per_part["on_post"]["firings_started"], 0.0);
    assert_eq!(dry.dry_firings.len(), firings.len());
}

#[test]
fn a_trigger_whose_source_does_not_fire_in_the_window_lists_none() {
    let late = SCHEDULED.replace("every: 1h }", "every: 1h, next_fire_at: 6h }");
    let (arch, profile) = files("late", &late, 0);
    let answer = dry_run(&arch, &profile, "4h");
    assert_eq!(answer["firings"], json!([]));
    assert_eq!(answer["triggers"][0]["trigger"], "wake");
    assert_eq!(answer["triggers"][0]["firings"], 0);
}

#[test]
fn sim_triggers_without_dry_run_is_refused() {
    let (arch, profile) = files("refused", SCHEDULED, 0);
    let err = cli::triggers(&TriggersOptions {
        architecture: &arch,
        profile: &profile,
        seed: None,
        horizon: None,
        dry_run: false,
    })
    .unwrap_err();
    assert_eq!(err.code, "dry_run_required");
}

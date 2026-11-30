//! The replay file of a simulated run (`replay.json`, `agenticspec-sim-replay/1`): per run, each
//! part's queue length, busy count and spend over simulated time and each link crossing, from the
//! recorded run. Writing it changes neither `result.json` nor `events.jsonl`.

use super::common::{ARCH, PROFILE, experiment_yaml, repo_root, scratch};
use agenticspec_sim::event_log::entry_of;
use agenticspec_sim::replay_file::{self, MOVES};
use agenticspec_sim::sim::Stamp;
use agenticspec_sim::{Experiment, cli};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// The small architecture, searched on three seeds, written with `--events` into `dir/<name>`.
fn written(dir: &Path, name: &str, events: bool) -> Value {
    std::fs::write(dir.join("small.yaml"), ARCH).unwrap();
    std::fs::write(dir.join("small-profile.yaml"), PROFILE).unwrap();
    let exp = experiment_yaml("fit", 6, 256).replace("seeds: 2", "seeds: 3");
    std::fs::write(dir.join("exp.yaml"), exp).unwrap();
    cli::run(
        &dir.join("exp.yaml"),
        &dir.join(name),
        Some(2),
        events,
        &mut Vec::new(),
    )
    .unwrap()
}

fn read_json(p: &Path) -> Value {
    serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap()
}

#[test]
fn the_kinds_that_move_an_item_are_listed() {
    assert_eq!(
        MOVES,
        &[
            "task_arrived",
            "task_started",
            "task_reworked",
            "task_failed",
            "merge_conflict",
            "task_claimed",
            "review_started",
            "task_rejected",
            "task_handed",
            "posted",
            "task_done",
            "duplicate_dropped",
            "build_queued",
            "build_started",
            "build_done",
            "build_killed",
            "question_asked",
            "trigger_fired",
            "firing_started",
            "firing_skipped",
        ]
    );
    for kind in MOVES {
        assert!(
            entry_of(kind, None).is_ok_and(|e| e.is_some()),
            "`{kind}` is not written to events.jsonl"
        );
    }
}

#[test]
fn the_replay_holds_both_variants_at_every_seed_and_a_record_per_moving_line() {
    let dir = scratch("replay-runs");
    let answer = written(&dir, "out", true);
    let result = read_json(&dir.join("out/result.json"));
    assert_ne!(
        result["best"]["params"], result["baseline"]["params"],
        "the fixture needs a best variant other than the baseline"
    );
    let replay = read_json(&dir.join("out/replay.json"));
    assert_eq!(replay["format"], replay_file::FORMAT);
    let runs = replay["runs"].as_array().unwrap();
    assert_eq!(runs.len(), 6, "{answer}");
    let labels: Vec<(String, u64)> = runs
        .iter()
        .map(|r| {
            (
                r["label"].as_str().unwrap().to_string(),
                r["seed_index"].as_u64().unwrap(),
            )
        })
        .collect();
    let want: Vec<(String, u64)> = ["baseline", "best"]
        .iter()
        .flat_map(|l| (0..3).map(move |s| (l.to_string(), s)))
        .collect();
    assert_eq!(labels, want);
    let shown: Vec<&Value> = runs.iter().filter(|r| r["events"] == true).collect();
    assert_eq!(shown.len(), 1);
    assert_eq!(shown[0]["label"], "best");
    assert_eq!(shown[0]["seed_index"], 0);

    // Every line of a kind that moves an item has a crossing or a counter change of its own,
    // and every record that names a line names one of those.
    let text = std::fs::read_to_string(dir.join("out/events.jsonl")).unwrap();
    let architecture = &result["architecture"];
    let moving: BTreeSet<u64> = text
        .lines()
        .map(|l| serde_json::from_str::<Value>(l).unwrap())
        .filter(|v| {
            let block = architecture["parts"][v["part"].as_str().unwrap()]["block"].as_str();
            MOVES.iter().any(|k| {
                entry_of(k, block)
                    .ok()
                    .flatten()
                    .is_some_and(|e| e.event == v["event"])
            })
        })
        .map(|v| v["seq"].as_u64().unwrap())
        .collect();
    assert!(moving.len() > 50, "{} moving lines", moving.len());
    let named = named(shown[0]);
    let missing: Vec<&u64> = moving.difference(&named).take(5).collect();
    assert!(
        missing.is_empty(),
        "moving lines without a record: {missing:?}"
    );
    let stray: Vec<&u64> = named.difference(&moving).take(5).collect();
    assert!(
        stray.is_empty(),
        "records of lines that move nothing: {stray:?}"
    );
}

/// The lines of `events.jsonl` the records of a run name.
fn named(run: &Value) -> BTreeSet<u64> {
    let mut named: BTreeSet<u64> = BTreeSet::new();
    for series in run["parts"].as_object().unwrap().values() {
        for c in series["counts"].as_array().unwrap() {
            named.insert(c[3].as_u64().unwrap());
        }
    }
    for c in run["crossings"].as_array().unwrap() {
        named.insert(c[5].as_u64().unwrap());
    }
    named.remove(&0);
    named
}

#[test]
fn every_moving_line_of_every_committed_baseline_has_a_record() {
    let mut kinds: BTreeSet<&str> = BTreeSet::new();
    for name in BASELINES {
        let e = experiment_named(name);
        let shown = e.baseline_shown().unwrap();
        let run = replay_file::run(&shown.architecture, &shown.run, e.horizon).unwrap();
        let named = named(&run);
        let mut seq = 0;
        let mut moving = BTreeSet::new();
        for s in &shown.run.timeline {
            let block = shown.architecture["parts"][s.part.as_str()]["block"].as_str();
            if entry_of(s.kind, block).unwrap().is_none() {
                continue;
            }
            seq += 1;
            if MOVES.contains(&s.kind) {
                moving.insert(seq);
                kinds.insert(s.kind);
                assert!(
                    named.contains(&seq),
                    "{name}: line {seq} ({s:?}) has no record"
                );
            }
        }
        let stray: Vec<&u64> = named.difference(&moving).take(5).collect();
        assert!(
            stray.is_empty(),
            "{name}: records of lines that move nothing: {stray:?}"
        );
    }
    let unreached: Vec<&&str> = MOVES.iter().filter(|k| !kinds.contains(*k)).collect();
    // A duplicate, a skipped firing and a lost merge occur in none of these baselines.
    assert!(
        unreached.len() <= 3,
        "the baselines reach too few kinds; not reached: {unreached:?}"
    );
}

/// Where an item is: waiting at a part, or worked by one.
#[derive(Debug, Clone, PartialEq)]
enum At {
    Queue(String),
    Busy(String),
}

/// The part a link from `part` carrying `carries` leads to, or comes from when `back`.
fn linked(arch: &Value, part: &str, carries: &str, back: bool) -> Option<String> {
    arch["links"].as_array()?.iter().find_map(|l| {
        let (near, far) = if back { ("to", "from") } else { ("from", "to") };
        (l[near] == part && l["carries"] == carries).then(|| l[far].as_str().unwrap().to_string())
    })
}

/// Queue length and busy count of each part at `t`, from the last move of each item at or
/// before `t` on the run's timeline.
fn counts_from_timeline(arch: &Value, timeline: &[Stamp], t: f64) -> BTreeMap<String, (u64, u64)> {
    let mut items: BTreeMap<(&str, usize), Option<At>> = BTreeMap::new();
    let mut claimed_at: BTreeMap<usize, String> = BTreeMap::new();
    for s in timeline.iter().filter(|s| s.t <= t) {
        let p = s.part.clone();
        let (space, id, to) = match s.kind {
            "task_arrived" | "task_failed" | "merge_conflict" | "task_handed" | "posted" => {
                ("task", s.task, Some(At::Queue(p)))
            }
            "task_started" | "task_reworked" | "review_started" => {
                ("task", s.task, Some(At::Busy(p)))
            }
            "task_claimed" => {
                claimed_at.insert(s.task.unwrap(), p.clone());
                let r = linked(arch, &p, "review", false).unwrap_or(p);
                ("task", s.task, Some(At::Queue(r)))
            }
            "task_rejected" => {
                let w = claimed_at
                    .get(&s.task.unwrap())
                    .cloned()
                    .or_else(|| linked(arch, &p, "review", true))
                    .unwrap_or(p);
                ("task", s.task, Some(At::Queue(w)))
            }
            "task_done" | "duplicate_dropped" => ("task", s.task, None),
            "build_queued" => ("claim", s.subject, Some(At::Queue(p))),
            "build_started" => ("claim", s.subject, Some(At::Busy(p))),
            "build_done" | "build_killed" => ("claim", s.subject, None),
            "trigger_fired" => ("firing", s.subject, Some(At::Queue(p))),
            "firing_started" | "firing_skipped" => ("firing", s.subject, None),
            _ => continue,
        };
        items.insert((space, id.unwrap()), to);
    }
    let mut out: BTreeMap<String, (u64, u64)> = BTreeMap::new();
    for at in items.values().flatten() {
        match at {
            At::Queue(p) => out.entry(p.clone()).or_default().0 += 1,
            At::Busy(p) => out.entry(p.clone()).or_default().1 += 1,
        }
    }
    out
}

/// The last entry of `series` at or before `t`, by its first column.
fn last_at(series: &Value, t: f64) -> Option<&Value> {
    series
        .as_array()
        .unwrap()
        .iter()
        .take_while(|p| p[0].as_f64().unwrap() <= t)
        .last()
}

fn replay_counts(run: &Value, t: f64) -> BTreeMap<String, (u64, u64)> {
    let mut out = BTreeMap::new();
    for (part, series) in run["parts"].as_object().unwrap() {
        if let Some(p) = last_at(&series["counts"], t) {
            let (q, b) = (p[1].as_u64().unwrap(), p[2].as_u64().unwrap());
            if q + b > 0 {
                out.insert(part.clone(), (q, b));
            }
        }
    }
    out
}

/// The committed experiments whose baselines the replay is held against.
const BASELINES: &[&str] = &[
    "orchestrator-workers-tuning",
    "reviewer-tuning",
    "scheduled-loops-tuning",
    "scope-partition-tuning",
    "shared-board-tuning",
    "workstation-tuning",
];

fn experiment_named(name: &str) -> Experiment {
    Experiment::load(&repo_root().join("experiments").join(format!("{name}.yaml"))).unwrap()
}

#[test]
fn queue_and_busy_at_five_times_equal_the_counts_of_the_timeline() {
    let small = {
        let y = |t: &str| agenticspec_sim::doc::parse_yaml(t).unwrap();
        Experiment::from_docs(y(&experiment_yaml("fit", 4, 256)), y(ARCH), y(PROFILE)).unwrap()
    };
    for e in std::iter::once(small).chain(BASELINES.iter().map(|n| experiment_named(n))) {
        let shown = e.baseline_shown().unwrap();
        let run = replay_file::run(&shown.architecture, &shown.run, e.horizon).unwrap();
        let mut busy_seen = false;
        for f in [0.1, 0.3, 0.5, 0.7, 0.9] {
            let t = e.horizon * f;
            let want = counts_from_timeline(&shown.architecture, &shown.run.timeline, t);
            busy_seen |= want.values().any(|(_, b)| *b > 0);
            assert_eq!(
                replay_counts(&run, t),
                want,
                "{} at {t} s",
                e.doc["experiment"]
            );
        }
        assert!(busy_seen, "{}: nothing busy", e.doc["experiment"]);
    }
}

#[test]
fn the_spend_of_each_part_at_the_end_equals_its_cost_in_the_result() {
    let dir = scratch("replay-spend");
    written(&dir, "out", true);
    let result = read_json(&dir.join("out/result.json"));
    let replay = read_json(&dir.join("out/replay.json"));
    let h = replay["horizon_seconds"].as_f64().unwrap();
    let mut checked = 0;
    for label in ["baseline", "best"] {
        let runs: Vec<&Value> = replay["runs"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|r| r["label"] == label)
            .collect();
        let n = runs.len() as f64;
        for (part, kpis) in result[label]["per_part"].as_object().unwrap() {
            let Some(cost) = kpis["cost_usd"]["value"].as_f64() else {
                continue;
            };
            // result.json holds the mean over the seeds, summed in seed order.
            let mut mean = 0.0;
            for r in &runs {
                let end =
                    last_at(&r["parts"][part]["spend"], h).map_or(0.0, |p| p[1].as_f64().unwrap());
                mean += end / n;
            }
            assert_eq!(mean, cost, "{label} {part}");
            checked += usize::from(cost > 0.0);
        }
    }
    assert!(checked >= 4, "{checked} parts with a cost");
}

#[test]
fn a_run_without_the_flag_writes_no_replay() {
    let dir = scratch("replay-none");
    written(&dir, "plain", false);
    assert!(!dir.join("plain").join(replay_file::FILE).exists());
}

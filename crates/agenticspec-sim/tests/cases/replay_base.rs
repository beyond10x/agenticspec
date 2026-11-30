//! Writing the replay file changes no committed result: `result.json` and `events.jsonl` of every
//! committed experiment keep the bytes they had before the replay file existed.

use super::common::repo_root;
use agenticspec_sim::event_log::{jsonl, log};
use agenticspec_sim::reader::sha256_hex;
use agenticspec_sim::{Experiment, run_shown};
use std::path::{Path, PathBuf};

/// The digests of `result.json` and `events.jsonl` of every committed experiment, run on one seed
/// with a search of two variants, as the simulator wrote them before the replay file.
/// `AGENTICSPEC_WRITE_REPLAY_BASE=1` writes them.
const BASE: &str = "tests/cases/replay_base.sha256";

fn committed() -> Vec<PathBuf> {
    let dir = repo_root().join("experiments");
    let mut paths: Vec<_> = std::fs::read_dir(&dir)
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "yaml"))
        .collect();
    paths.sort();
    assert!(paths.len() >= 6, "{paths:?}");
    paths
}

/// The experiment at `path`, cut to one seed and a search of two variants.
fn short(path: &Path) -> Experiment {
    let mut e = Experiment::load(path).unwrap();
    e.seeds = 1;
    e.search.mode = "fit".into();
    e.search.budget = 2;
    e
}

fn digests() -> String {
    let mut out = String::new();
    for path in committed() {
        let e = short(&path);
        let (result, shown) = run_shown(&e, 2).unwrap();
        let mut text = serde_json::to_string_pretty(&result).unwrap();
        text.push('\n');
        let events = jsonl(&log(&shown.architecture, &shown.run.timeline).unwrap());
        let name = path.file_stem().unwrap().to_string_lossy().into_owned();
        out.push_str(&format!(
            "{}  {name}/result.json\n",
            sha256_hex(text.as_bytes())
        ));
        out.push_str(&format!(
            "{}  {name}/events.jsonl\n",
            sha256_hex(events.as_bytes())
        ));
    }
    out
}

#[test]
fn every_committed_experiment_keeps_its_result_and_log_bytes() {
    let file = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(BASE);
    let now = digests();
    if std::env::var_os("AGENTICSPEC_WRITE_REPLAY_BASE").is_some() {
        std::fs::write(&file, &now).unwrap();
    }
    let base = std::fs::read_to_string(&file)
        .unwrap_or_else(|e| panic!("{}: {e}; write it before the replay file", file.display()));
    assert_eq!(now, base, "a result.json or events.jsonl changed its bytes");
}

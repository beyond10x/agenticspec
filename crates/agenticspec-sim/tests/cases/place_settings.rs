//! The settings table says what the blocks do: a workspace's `kind` is the block's
//! `WorkspaceKind`, a pool has the capacity its block requires and the claim time limit unless it
//! is a work queue, and grants in the block's `PoolOrder` (queue order or priority), a question
//! names its default and its deadline together or neither, as its block asks. `agentic.kpi.Block`
//! names every block a KPI can belong to.

use super::common::{ARCH, repo_root, yaml};
use agenticspec_sim::check::check;
use serde_json::{Value, json};

/// The `setting_invalid` refusals of `a` as (part, setting).
fn invalid(a: &Value) -> Vec<(String, String)> {
    check(a)
        .iter()
        .filter(|r| r.rule() == "setting_invalid")
        .map(|r| {
            let line = r.to_string();
            let setting = line
                .split_once("setting `")
                .and_then(|(_, rest)| rest.split('`').next())
                .unwrap_or_default()
                .to_string();
            (r.part().to_string(), setting)
        })
        .collect()
}

fn with_part(part: &str, v: Value) -> Value {
    let mut a = yaml(ARCH);
    a["parts"][part] = v;
    a
}

#[test]
fn a_workspace_kind_is_one_the_block_declares() {
    for kind in ["checkout", "scratch_copy", "worktree", "ScratchCopy"] {
        let mut a = yaml(ARCH);
        a["parts"]["tree"]["kind"] = json!(kind);
        assert_eq!(invalid(&a), vec![], "kind {kind}");
    }
    for kind in ["snapshot", "clone"] {
        let mut a = yaml(ARCH);
        a["parts"]["tree"]["kind"] = json!(kind);
        assert_eq!(
            invalid(&a),
            vec![("tree".to_string(), "kind".to_string())],
            "kind {kind}"
        );
    }
}

#[test]
fn a_pool_without_its_capacity_or_claim_time_limit_is_refused() {
    for missing in ["capacity", "job_limit"] {
        let mut a = yaml(ARCH);
        a["parts"]["builds"]
            .as_object_mut()
            .unwrap()
            .remove(missing);
        assert_eq!(
            invalid(&a),
            vec![("builds".to_string(), missing.to_string())],
            "without {missing}"
        );
    }
}

#[test]
fn a_queue_pool_needs_no_claim_time_limit() {
    for kind in ["queue", "Queue"] {
        let a = with_part(
            "builds",
            json!({"block": "pool", "kind": kind, "capacity": 4}),
        );
        assert_eq!(check(&a), vec![], "kind {kind} without job_limit");
    }
    let a = with_part(
        "builds",
        json!({"block": "pool", "kind": {"value": "queue", "vary": ["queue"]}, "capacity": 4}),
    );
    assert_eq!(check(&a), vec![], "a marked kind is judged by its value");
    for part in [
        json!({"block": "pool", "kind": "build_slots", "capacity": 4}),
        json!({"block": "pool", "capacity": 4}),
    ] {
        assert_eq!(
            invalid(&with_part("builds", part.clone())),
            vec![("builds".to_string(), "job_limit".to_string())],
            "{part}"
        );
    }
}

#[test]
fn a_pool_grants_in_the_order_it_names() {
    assert_eq!(
        agenticspec_sim::settings::enum_variants("agentic.resource.PoolOrder"),
        Some(vec!["fifo".to_string(), "priority".to_string()])
    );
    let s = agenticspec_sim::settings::table()
        .setting("pool", "order")
        .expect("a pool part declares its order");
    assert_eq!(s.default, Some(json!("fifo")));
    for order in ["fifo", "priority", "Priority"] {
        let mut a = yaml(ARCH);
        a["parts"]["builds"]["order"] = json!(order);
        assert_eq!(check(&a), vec![], "order {order}");
    }
    let mut a = yaml(ARCH);
    a["parts"]["builds"]["order"] = json!("lifo");
    assert_eq!(
        invalid(&a),
        vec![("builds".to_string(), "order".to_string())]
    );
}

#[test]
fn a_question_part_names_its_default_and_deadline_together_or_neither() {
    let part = |extra: Value| {
        let mut p = json!({"block": "question"});
        for (k, v) in extra.as_object().unwrap() {
            p[k] = v.clone();
        }
        p
    };
    let both = json!({"default": "A", "default_after": "15m"});
    assert_eq!(invalid(&with_part("ask", part(both))), vec![]);
    assert_eq!(
        invalid(&with_part("ask", part(json!({})))),
        vec![],
        "a question part without a default never defaults"
    );
    assert_eq!(
        invalid(&with_part("ask", part(json!({"default_after": "15m"})))),
        vec![("ask".to_string(), "default".to_string())]
    );
    assert_eq!(
        invalid(&with_part("ask", part(json!({"default": "A"})))),
        vec![("ask".to_string(), "default_after".to_string())]
    );
}

#[test]
fn a_required_setting_may_be_a_marked_place() {
    let mut a = yaml(ARCH);
    a["parts"]["builds"]["job_limit"] = json!({"value": "10m", "vary": ["5m", "10m"]});
    assert_eq!(invalid(&a), vec![]);
}

/// The blocks of layers 1 to 9 as the part kinds name them: the file stems of
/// `blocks/ess-inputs.yaml` under a numbered layer other than the foundation (0) and the
/// evaluation (10), `_` for `-` (`time-source.yaml` is the block `time_source`).
fn layered_blocks() -> Vec<String> {
    let text = std::fs::read_to_string(repo_root().join("blocks/ess-inputs.yaml")).unwrap();
    let doc = yaml(&text);
    doc["specification"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|f| f.as_str())
        .filter_map(|f| {
            let (dir, file) = f.split_once('/')?;
            let layer: u32 = dir.split('-').next()?.parse().ok()?;
            (1..=9)
                .contains(&layer)
                .then(|| file.trim_end_matches(".yaml").replace('-', "_"))
        })
        .collect()
}

#[test]
fn the_kpi_block_enum_names_every_block_of_the_layers() {
    let variants = agenticspec_sim::settings::enum_variants("agentic.kpi.Block")
        .expect("the kpi block declares Block");
    let blocks = layered_blocks();
    assert!(blocks.len() >= 20, "{blocks:?}");
    let missing: Vec<&String> = blocks.iter().filter(|b| !variants.contains(b)).collect();
    assert!(missing.is_empty(), "Block lacks {missing:?}");
    assert!(variants.contains(&"run".to_string()));
}

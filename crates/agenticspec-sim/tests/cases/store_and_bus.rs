//! Store parts and event buses in an architecture document: the part kind `store` with its
//! settings `kind`, `scope`, `retention` and `vectors`, a `channel` of kind `event` as a named
//! bus, and the four rules of the check over them. A part reaches a store only over a `record` or
//! `read` link and a bus only over an `event` link; a semantic store that makes its own vectors
//! reaches a model over `model_call`; the sandbox of a part that reaches an external store names
//! it in its `egress`. The documents of the acceptance are files beside this one, also run
//! through the command line (`crates/agenticspec/tests/sim/mod.rs`).

use super::common::{repo_root, scratch, yaml};
use agenticspec_sim::check::{GATE_KPIS, check};
use agenticspec_sim::cli;
use serde_json::{Value, json};
use std::path::PathBuf;

fn fixture(name: &str) -> PathBuf {
    repo_root().join(format!(
        "crates/agenticspec-sim/tests/cases/store_and_bus/{name}.yaml"
    ))
}

fn doc(name: &str) -> Value {
    yaml(&std::fs::read_to_string(fixture(name)).expect("fixture reads"))
}

fn refused(a: &Value) -> Vec<(String, String)> {
    check(a)
        .iter()
        .map(|r| (r.rule().to_string(), r.part().to_string()))
        .collect()
}

fn only(a: &Value, rule: &str, part: &str) {
    assert!(GATE_KPIS.contains(&rule), "{rule} is not a gate KPI");
    assert_eq!(refused(a), vec![(rule.to_string(), part.to_string())]);
}

fn push_link(a: &mut Value, link: Value) {
    a["links"].as_array_mut().unwrap().push(link);
}

/// `sim check` of `a`, written to a file of its own.
fn sim_check(name: &str, a: &Value) -> Result<Value, cli::Refusal> {
    let dir = scratch(&format!("store-and-bus-{name}"));
    let file = dir.join("architecture.yaml");
    std::fs::write(&file, serde_yaml_ng::to_string(a).unwrap()).unwrap();
    cli::check(&file)
}

#[test]
fn a_record_store_written_over_record_and_read_over_read_is_accepted() {
    let a = doc("accepted");
    assert_eq!(refused(&a), vec![]);
    let accepted = cli::check(&fixture("accepted")).expect("sim check accepts it");
    assert_eq!(accepted["architecture"], "store-accepted");
}

#[test]
fn a_part_that_reaches_a_store_over_no_read_link_is_refused_by_part_and_store() {
    let a = doc("read-without-link");
    only(&a, "store_reach_not_record_or_read", "reviewer");
    let err = cli::check(&fixture("read-without-link")).unwrap_err();
    assert_eq!(err.code, "architecture_refused");
    assert!(
        err.detail
            .contains("store_reach_not_record_or_read: part `reviewer`"),
        "{}",
        err.detail
    );
    assert!(err.detail.contains("store `evidence`"), "{}", err.detail);
}

#[test]
fn a_semantic_store_that_makes_vectors_and_reaches_a_model_is_accepted() {
    let mut a = doc("semantic-without-model");
    push_link(
        &mut a,
        json!({"from": "memory", "to": "gateway", "carries": "model_call"}),
    );
    assert_eq!(refused(&a), vec![]);
    assert!(sim_check("semantic-with-model", &a).is_ok());
}

#[test]
fn a_semantic_store_given_its_vectors_needs_no_model_path() {
    let mut a = doc("semantic-without-model");
    a["parts"]["memory"]["vectors"] = json!("supplied");
    assert_eq!(refused(&a), vec![]);
    a["parts"]["memory"]
        .as_object_mut()
        .unwrap()
        .remove("vectors");
    assert_eq!(
        refused(&a),
        vec![],
        "a semantic store is given its vectors by default"
    );
}

#[test]
fn a_semantic_store_that_makes_vectors_with_no_model_path_is_refused_by_name() {
    let a = doc("semantic-without-model");
    only(&a, "semantic_store_without_model", "memory");
    let err = cli::check(&fixture("semantic-without-model")).unwrap_err();
    assert_eq!(err.code, "architecture_refused");
    assert!(
        err.detail
            .contains("semantic_store_without_model: part `memory`"),
        "{}",
        err.detail
    );
}

#[test]
fn an_external_store_named_in_the_sandbox_egress_is_accepted() {
    let mut a = doc("external-outside-egress");
    a["parts"]["box"]["egress"] = json!(["gateway", "shared"]);
    assert_eq!(refused(&a), vec![]);
    assert!(sim_check("external-in-egress", &a).is_ok());
}

#[test]
fn an_external_store_outside_the_sandbox_egress_is_refused_by_sandbox_and_store() {
    let a = doc("external-outside-egress");
    only(&a, "external_store_not_in_egress", "box");
    let err = cli::check(&fixture("external-outside-egress")).unwrap_err();
    assert_eq!(err.code, "architecture_refused");
    assert!(
        err.detail
            .contains("external_store_not_in_egress: part `box`"),
        "{}",
        err.detail
    );
    assert!(err.detail.contains("store `shared`"), "{}", err.detail);
}

#[test]
fn a_store_of_the_architecture_needs_no_egress() {
    let mut a = doc("external-outside-egress");
    a["parts"]["shared"]
        .as_object_mut()
        .unwrap()
        .remove("scope");
    assert_eq!(refused(&a), vec![]);
}

/// The accepted document with an event bus: the worker emits on it, the reviewer subscribes.
fn with_bus() -> Value {
    let mut a = doc("accepted");
    a["parts"]["bus"] = json!({"block": "channel", "kind": "event", "distribution": "topic"});
    push_link(
        &mut a,
        json!({"from": "worker", "to": "bus", "carries": "event"}),
    );
    push_link(
        &mut a,
        json!({"from": "bus", "to": "reviewer", "carries": "event"}),
    );
    a
}

#[test]
fn a_bus_reached_over_event_links_is_accepted() {
    let a = with_bus();
    assert_eq!(refused(&a), vec![]);
    assert!(sim_check("bus", &a).is_ok());
}

#[test]
fn a_part_that_reaches_a_bus_over_a_link_that_is_no_event_is_refused() {
    let mut a = with_bus();
    a["links"][7]["carries"] = json!("message");
    only(&a, "bus_reach_not_event", "worker");
    let mut a = with_bus();
    a["links"][8]["carries"] = json!("message");
    only(&a, "bus_reach_not_event", "reviewer");
}

#[test]
fn a_channel_of_another_kind_is_no_bus() {
    let mut a = with_bus();
    a["parts"]["bus"]["kind"] = json!("agent_message");
    a["links"][7]["carries"] = json!("message");
    a["links"][8]["carries"] = json!("message");
    assert_eq!(refused(&a), vec![]);
}

#[test]
fn the_settings_of_a_store_part_are_typed() {
    let setting = |a: &Value| -> Vec<(String, String)> {
        check(a)
            .iter()
            .map(|r| (r.rule().to_string(), r.to_string()))
            .collect()
    };
    for retention in [json!("30d"), json!("run"), json!("forever"), json!(3600)] {
        let mut a = doc("accepted");
        a["parts"]["evidence"]["retention"] = retention.clone();
        assert_eq!(refused(&a), vec![], "retention {retention}");
    }
    let mut a = doc("accepted");
    a["parts"]["evidence"]["retention"] = json!("sometimes");
    only(&a, "setting_invalid", "evidence");

    let mut a = doc("accepted");
    a["parts"]["evidence"]
        .as_object_mut()
        .unwrap()
        .remove("kind");
    only(&a, "setting_invalid", "evidence");

    let mut a = doc("accepted");
    a["parts"]["evidence"]["scope"] = json!("part");
    only(&a, "setting_invalid", "evidence");
    let line = &setting(&a)[0].1;
    assert!(line.contains("per"), "{line}");
    a["parts"]["evidence"]["per"] = json!("worker");
    assert_eq!(refused(&a), vec![]);

    let mut a = doc("accepted");
    a["parts"]["evidence"]["vectors"] = json!("made");
    only(&a, "setting_invalid", "evidence");
}

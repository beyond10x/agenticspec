//! Decision kinds set by policy: an architecture declares its kinds under `decision_kinds`, and a
//! question part names one with `decision_kind`. `sim check` refuses a kind the architecture does
//! not declare (`decision_kind_unknown`) and a default on a question part of a kind that never
//! takes one, as the question block refuses it (`DefaultForbiddenForKind`).

use super::common::{repo_root, scratch, yaml};
use agenticspec_sim::check::{GATE_KPIS, check};
use agenticspec_sim::cli;
use serde_json::{Value, json};
use std::path::PathBuf;

fn fixture() -> PathBuf {
    repo_root().join("crates/agenticspec-sim/tests/cases/decision_kinds/money.yaml")
}

fn doc() -> Value {
    yaml(&std::fs::read_to_string(fixture()).expect("fixture reads"))
}

fn refused(a: &Value) -> Vec<(String, String)> {
    check(a)
        .iter()
        .map(|r| (r.rule().to_string(), r.part().to_string()))
        .collect()
}

/// `sim check` of `a`, written to a file of its own.
fn sim_check(name: &str, a: &Value) -> Result<Value, cli::Refusal> {
    let dir = scratch(&format!("decision-kinds-{name}"));
    let file = dir.join("architecture.yaml");
    std::fs::write(&file, serde_yaml_ng::to_string(a).unwrap()).unwrap();
    cli::check(&file)
}

#[test]
fn a_question_part_of_a_declared_kind_without_a_default_is_accepted() {
    let a = doc();
    assert_eq!(a["parts"]["decision"]["decision_kind"], "money");
    assert!(a["parts"]["decision"]["default"].is_null());
    assert_eq!(refused(&a), vec![]);
    let accepted = cli::check(&fixture()).expect("sim check accepts it");
    assert_eq!(accepted["architecture"], "decision-kinds");
}

#[test]
fn a_question_part_of_an_undeclared_kind_is_refused() {
    assert!(GATE_KPIS.contains(&"decision_kind_unknown"));
    let mut a = doc();
    a["decision_kinds"].as_object_mut().unwrap().remove("money");
    assert_eq!(
        refused(&a),
        vec![("decision_kind_unknown".to_string(), "decision".to_string())]
    );
    let err = sim_check("undeclared", &a).unwrap_err();
    assert_eq!(err.code, "architecture_refused");
    assert!(
        err.detail
            .contains("decision_kind_unknown: part `decision`: decision kind `money`"),
        "{}",
        err.detail
    );
    a.as_object_mut().unwrap().remove("decision_kinds");
    assert_eq!(
        refused(&a),
        vec![("decision_kind_unknown".to_string(), "decision".to_string())],
        "an architecture without decision_kinds declares none"
    );
}

#[test]
fn a_default_on_a_question_part_of_a_kind_that_never_defaults_is_refused() {
    let mut a = doc();
    a["parts"]["decision"]["default"] = json!("A");
    a["parts"]["decision"]["default_after"] = json!("15m");
    assert_eq!(
        refused(&a),
        vec![("setting_invalid".to_string(), "decision".to_string())]
    );
    assert!(check(&a)[0].to_string().contains("setting `default`"));
    a["parts"]["decision"]["decision_kind"] = json!("routine");
    assert_eq!(refused(&a), vec![], "a kind that defaults takes a default");
}

//! An authority over each tool call: a `call` link from an agent part to a tool part names with
//! `under` the authority part that decides it and, unless the tool's `category` says it, with
//! `action_class` the class of actions it allows. Such a link is one standing grant of that
//! authority, and a call no such link allows is denied. `sim check` refuses what does not fit
//! (`under_not_authority`, `link_grant_invalid`, `ungoverned_tool_call`, `setting_invalid` for a
//! tool's `inputs`); `sim contract` writes the `grants` section, checks it with `--check` and on a
//! runtime's trace with `--trace`.

use super::common::{repo_root, scratch};
use super::sandbox_endpoints::{doc, fixture};
use agenticspec_sim::check::{GATE_KPIS, check};
use agenticspec_sim::cli::{self, ContractOptions};
use agenticspec_sim::contract::predicate::Predicate;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

fn refused(a: &Value) -> Vec<(String, String)> {
    check(a)
        .iter()
        .map(|r| (r.rule().to_string(), r.part().to_string()))
        .collect()
}

fn only(a: &Value, rule: &str, part: &str) -> String {
    assert!(GATE_KPIS.contains(&rule), "{rule} is not a gate KPI");
    assert_eq!(
        refused(a),
        vec![(rule.to_string(), part.to_string())],
        "{:?}",
        check(a).iter().map(ToString::to_string).collect::<Vec<_>>()
    );
    check(a)[0].to_string()
}

fn push_link(a: &mut Value, link: Value) {
    a["links"].as_array_mut().unwrap().push(link);
}

fn case(name: &str) -> PathBuf {
    repo_root().join(format!(
        "crates/agenticspec-sim/tests/cases/tool_call_authority/{name}"
    ))
}

fn contract(
    architecture: &Path,
    out: Option<&Path>,
    check: Option<&Path>,
    trace: Option<&Path>,
    log: &mut Vec<u8>,
) -> Result<Value, cli::Refusal> {
    let root = repo_root();
    cli::contract(
        &ContractOptions {
            architecture,
            ports: Some(&root.join("blocks/ports.json")),
            out,
            check,
            suite: None,
            trace,
            kpis: Some(&root.join("kpis/catalogue.yaml")),
        },
        log,
    )
}

const GOVERNED: &str = "every harness.tool-call@worker inside authority.decision@guard";

#[test]
fn under_a_part_that_is_no_authority_or_a_budget_is_refused() {
    let mut a = doc();
    a["links"][2]["under"] = json!("worker");
    let line = only(&a, "under_not_authority", "worker");
    assert!(line.contains("link 2"), "{line}");

    let mut a = doc();
    a["parts"]["spend"] = json!({"block": "authority", "kind": "budget"});
    a["links"][2]["under"] = json!("spend");
    let line = only(&a, "under_not_authority", "spend");
    assert!(line.contains("budget"), "{line}");

    // A part nobody declared is an unknown link part.
    let mut a = doc();
    a["links"][2]["under"] = json!("nobody");
    only(&a, "unknown_link_parts", "nobody");
}

#[test]
fn a_grant_on_a_link_that_cannot_carry_one_is_refused() {
    // An action class without an authority.
    let mut a = doc();
    push_link(
        &mut a,
        json!({"from": "launcher", "to": "worker", "carries": "message", "action_class": "edit"}),
    );
    let line = only(&a, "link_grant_invalid", "launcher");
    assert!(line.contains("`under`"), "{line}");

    // `under` on the model call.
    let mut a = doc();
    a["links"][1]["under"] = json!("guard");
    let line = only(&a, "link_grant_invalid", "worker");
    assert!(
        line.contains("call link from an agent part to a tool part"),
        "{line}"
    );

    // `under` on a call link to a part that is no tool.
    let mut a = doc();
    a["parts"]["helper"] = json!({"block": "agent", "harness": "coding"});
    push_link(
        &mut a,
        json!({"from": "helper", "to": "model", "carries": "model_call"}),
    );
    push_link(
        &mut a,
        json!({"from": "worker", "to": "helper", "carries": "call", "under": "guard"}),
    );
    only(&a, "link_grant_invalid", "worker");

    // `under` on the link to a tool without a category, and no action class.
    let mut a = doc();
    a["links"][4]
        .as_object_mut()
        .unwrap()
        .remove("action_class");
    let line = only(&a, "link_grant_invalid", "worker");
    assert!(line.contains("`edit`"), "{line}");
    assert!(line.contains("action_class"), "{line}");

    // An action class beside a tool category that differs.
    let mut a = doc();
    a["links"][2]["action_class"] = json!("edit");
    let line = only(&a, "link_grant_invalid", "worker");
    assert!(line.contains("category `read`"), "{line}");
    a["links"][2]["action_class"] = json!("read");
    assert_eq!(
        refused(&a),
        Vec::<(String, String)>::new(),
        "the same class"
    );

    // An action class that is no tool category.
    let mut a = doc();
    a["links"][2]["action_class"] = json!("launch");
    let line = only(&a, "link_grant_invalid", "worker");
    assert!(line.contains("`launch`"), "{line}");
}

#[test]
fn a_tool_call_under_no_authority_beside_governed_ones_is_refused() {
    let mut a = doc();
    a["parts"]["shell"] = json!({"block": "tool", "category": "execute", "via": "bridge"});
    push_link(
        &mut a,
        json!({"from": "worker", "to": "shell", "carries": "call"}),
    );
    let line = only(&a, "ungoverned_tool_call", "worker");
    assert!(line.contains("`shell`"), "{line}");
    a["links"][8]["under"] = json!("guard");
    assert_eq!(refused(&a), Vec::<(String, String)>::new());
}

#[test]
fn a_tool_input_of_no_known_type_is_refused() {
    let mut a = doc();
    a["parts"]["read"]["inputs"] = json!({"path": "text"});
    let line = only(&a, "setting_invalid", "read");
    assert!(line.contains("setting `inputs`"), "{line}");
    for bad in [
        json!({"Path": "string"}),
        json!({"path": "string??"}),
        json!(["path"]),
        json!({"path": 1}),
    ] {
        a["parts"]["read"]["inputs"] = bad.clone();
        only(&a, "setting_invalid", "read");
    }
    a["parts"]["read"]["inputs"] =
        json!({"a": "string", "b": "integer?", "c": "number", "d_1": "boolean?"});
    assert_eq!(refused(&a), Vec::<(String, String)>::new());
}

#[test]
fn a_part_named_with_a_hyphen_checks_clean_and_its_contract_parses() {
    let a = doc();
    assert!(a["parts"]["draft-commit"].is_object());
    assert_eq!(refused(&a), Vec::<(String, String)>::new());
    let dir = scratch("tool-call-authority-hyphen");
    let out = dir.join("contract.yaml");
    contract(&fixture(), Some(&out), None, None, &mut Vec::new()).unwrap();
    let c = agenticspec_sim::doc::load_yaml(&out).unwrap();
    let inv = c["invariants"]
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["link"] == "worker -> draft-commit carries call")
        .expect("the invariant of the draft-commit link");
    assert_eq!(inv["predicate"], GOVERNED);
    Predicate::parse(inv["predicate"].as_str().unwrap()).unwrap();
    let to = Predicate::parse("every harness.tool-call@worker to draft-commit").unwrap();
    assert_eq!(
        to.to_string(),
        "every harness.tool-call@worker to draft-commit"
    );
}

#[test]
fn the_contract_writes_the_grants_and_the_governed_invariants() {
    let dir = scratch("tool-call-authority-contract");
    let out = dir.join("contract.yaml");
    contract(&fixture(), Some(&out), None, None, &mut Vec::new()).unwrap();
    let text = std::fs::read_to_string(&out).unwrap();
    let grants = [
        "grants:",
        "  - authority: guard",
        "    default: deny",
        "    rules:",
        "      - {from: worker, to: read, action_class: read, inputs: {change_set_id: string, path: string}}",
        "      - {from: worker, to: navigate, action_class: other, inputs: {change_set_id: string, symbol: string}}",
        "      - {from: worker, to: edit, action_class: edit, inputs: {change_set_id: string, patch: string, path: string}}",
        "      - {from: worker, to: observe, action_class: read, inputs: {change_set_id: string, since: \"integer?\"}}",
        "      - {from: worker, to: run, action_class: execute, inputs: {change_set_id: string, command: string, timeout_seconds: \"number?\"}}",
        "      - {from: worker, to: draft-commit, action_class: plan, inputs: {change_set_id: string, message: string, sign: \"boolean?\"}}",
        "border: []",
    ]
    .join("\n");
    assert!(text.contains(&grants), "{text}");
    assert!(
        text.find("invariants:").unwrap() < text.find("grants:").unwrap(),
        "{text}"
    );
    let c = agenticspec_sim::doc::load_yaml(&out).unwrap();
    let governed: Vec<&Value> = c["invariants"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|i| i["port"] == "harness.tool-call")
        .collect();
    assert_eq!(governed.len(), 6);
    for i in governed {
        assert_eq!(i["within"], "authority.decision", "{i}");
        assert_eq!(i["predicate"], GOVERNED, "{i}");
    }
    assert!(
        c["ports"]
            .as_array()
            .unwrap()
            .iter()
            .any(|p| p["part"] == "guard" && p["port"] == "authority.decision")
    );
    let sandbox = c["ports"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["port"] == "sandbox.sandbox")
        .unwrap();
    assert_eq!(
        sandbox["settings"]["egress"],
        json!(["bridge", "model-gateway"])
    );
    assert_eq!(sandbox["settings"]["secrets"], json!(["bridge-token"]));

    // --check passes on it, and refuses a copy with one rule's class changed.
    contract(&fixture(), None, Some(&out), None, &mut Vec::new()).expect("--check passes");
    let changed = dir.join("changed.yaml");
    let edited = text.replacen(
        "to: read, action_class: read",
        "to: read, action_class: edit",
        1,
    );
    assert_ne!(edited, text);
    std::fs::write(&changed, edited).unwrap();
    let r = contract(&fixture(), None, Some(&changed), None, &mut Vec::new()).unwrap_err();
    assert_eq!(r.code, "contract_refused", "{}", r.detail);
    assert!(r.detail.contains("grants"), "{}", r.detail);
}

#[test]
fn a_document_without_a_governed_link_writes_no_grants() {
    let dir = scratch("tool-call-authority-none");
    let out = dir.join("contract.yaml");
    contract(
        &repo_root().join("architectures/workstation.yaml"),
        Some(&out),
        None,
        None,
        &mut Vec::new(),
    )
    .unwrap();
    let text = std::fs::read_to_string(&out).unwrap();
    assert!(!text.contains("grants"), "{text}");
}

fn lines(log: &[u8]) -> Vec<String> {
    String::from_utf8(log.to_vec())
        .unwrap()
        .lines()
        .map(str::to_owned)
        .collect()
}

#[test]
fn a_trace_of_an_allowed_call_holds_the_grants() {
    let mut log = Vec::new();
    contract(
        &fixture(),
        None,
        None,
        Some(&case("allowed.json")),
        &mut log,
    )
    .unwrap_or_else(|r| panic!("{}: {}", r.code, r.detail));
    let lines = lines(&log);
    assert!(
        lines.contains(&"held        grants guard (1 uses)".to_string()),
        "{lines:?}"
    );
}

#[test]
fn a_trace_of_a_call_no_rule_allows_violates_the_grants() {
    let mut log = Vec::new();
    let r = contract(
        &fixture(),
        None,
        None,
        Some(&case("unallowed.json")),
        &mut log,
    )
    .unwrap_err();
    let detail = "harness.tool-call@worker: event 5 to shell, which no rule of guard allows";
    let lines = lines(&log);
    assert!(
        lines.contains(&format!("violated    grants guard (2 uses): {detail}")),
        "{lines:?}"
    );
    assert_eq!(r.code, "invariant_violated", "{}", r.detail);
    assert!(
        r.detail.contains(&format!("link `grants guard`: {detail}")),
        "{}",
        r.detail
    );
}

#[test]
fn a_trace_that_does_not_record_tool_calls_does_not_check_the_grants() {
    let mut log = Vec::new();
    contract(
        &fixture(),
        None,
        None,
        Some(&case("unrecorded.json")),
        &mut log,
    )
    .unwrap_or_else(|r| panic!("{}: {}", r.code, r.detail));
    let lines = lines(&log);
    assert!(
        lines.contains(
            &"not_checked grants guard (0 uses): the trace does not record harness.tool-call"
                .to_string()
        ),
        "{lines:?}"
    );
}

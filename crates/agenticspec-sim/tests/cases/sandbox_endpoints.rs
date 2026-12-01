//! Sandbox egress to named endpoints and the sandbox's secrets: an architecture names its
//! endpoints under `endpoints:` (an outbound destination the binding addresses, or one dialled in
//! over an ingress), a sandbox's `egress` names parts or endpoints and its `secrets` the secrets
//! what runs in it may read, and a tool or model part names with `via` the endpoint it is reached
//! through. `sim check` refuses what does not fit (`endpoint_invalid`, `egress_without_part`,
//! `via_without_endpoint`, `via_not_in_egress`, `setting_invalid`), and `deploy bundle` asks the
//! binding for an egress to each endpoint without an ingress and for each secret of a sandbox.

use super::common::{accepts_hosting_core_runtime, repo_root, scratch, yaml};
use agenticspec_sim::check::{GATE_KPIS, check};
use agenticspec_sim::cli::{self, BundleOptions, CheckOptions};
use agenticspec_sim::doc::load_yaml;
use agenticspec_sim::whole::measure;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

pub fn fixture() -> PathBuf {
    repo_root().join("crates/agenticspec-sim/tests/cases/sandbox_endpoints/launched.yaml")
}

fn binding() -> PathBuf {
    repo_root().join("crates/agenticspec-sim/tests/cases/sandbox_endpoints/launched.binding.yaml")
}

pub fn doc() -> Value {
    load_yaml(&fixture()).expect("fixture reads")
}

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

fn write(dir: &Path, name: &str, v: &Value) -> PathBuf {
    let file = dir.join(name);
    std::fs::write(&file, serde_yaml_ng::to_string(v).unwrap()).unwrap();
    file
}

fn sim_check(path: &Path) -> Result<Value, cli::Refusal> {
    let root = repo_root();
    cli::check_with(&CheckOptions {
        architecture: path,
        ports: Some(&root.join("blocks/ports.json")),
        kpis: Some(&root.join("kpis/catalogue.yaml")),
    })
}

fn bundle(architecture: &Path, binding: &Path) -> Result<Value, cli::Refusal> {
    let root = repo_root();
    let accepts = accepts_hosting_core_runtime();
    cli::deploy_bundle(&BundleOptions {
        architecture,
        binding,
        out: None,
        ports: Some(&root.join("blocks/ports.json")),
        accepts: Some(&accepts),
        kpis: Some(&root.join("kpis/catalogue.yaml")),
    })
}

#[test]
fn the_launched_worker_checks_clean_and_has_two_egress_targets() {
    let a = doc();
    assert_eq!(refused(&a), Vec::<(String, String)>::new());
    let out = sim_check(&fixture()).expect("sim check accepts it");
    assert_eq!(out["kpis"]["egress_targets"], 2, "{out}");
    let egress = measure(&a)
        .into_iter()
        .find(|(k, _)| *k == "egress_targets")
        .unwrap()
        .1;
    assert_eq!(egress, 2.0);
}

#[test]
fn an_egress_that_names_neither_a_part_nor_an_endpoint_is_refused() {
    // The sandbox keeps the gateway it must name (`via_not_in_egress`) and names one name more.
    let mut a = doc();
    a["parts"]["box"]["egress"] = json!(["bridge", "model-gateway", "nowhere"]);
    let line = only(&a, "egress_without_part", "box");
    assert!(line.contains("`nowhere`"), "{line}");
    assert!(line.contains("no part and no endpoint"), "{line}");
}

#[test]
fn an_endpoint_is_refused_by_its_name_its_keys_and_its_ingress() {
    // A name that is no destination name: `model_gateway` holds an underscore.
    let mut a = doc();
    a["endpoints"]["model_gateway"] = json!({});
    let line = only(&a, "endpoint_invalid", "model_gateway");
    assert!(line.contains("^[a-z][a-z0-9-]*$"), "{line}");

    // A name a part has.
    let mut a = doc();
    a["endpoints"]["worker"] = json!({});
    let line = only(&a, "endpoint_invalid", "worker");
    assert!(line.contains("part"), "{line}");

    // An address: the binding's, never the architecture's.
    let mut a = doc();
    a["endpoints"]["model-gateway"]["address"] = json!("gateway.example:443");
    let line = only(&a, "endpoint_invalid", "model-gateway");
    assert!(line.contains("`address`"), "{line}");

    // An ingress the document does not have.
    let mut a = doc();
    a["endpoints"]["bridge"]["ingress"] = json!("nowhere");
    let line = only(&a, "endpoint_invalid", "bridge");
    assert!(line.contains("`ingress`"), "{line}");
    assert!(line.contains("`nowhere`"), "{line}");

    // `endpoints` that is no map.
    let mut a = doc();
    a["endpoints"] = json!(["bridge"]);
    let r = check(&a);
    assert_eq!(r[0].rule(), "endpoint_invalid", "{r:?}");
}

#[test]
fn a_via_that_names_no_endpoint_is_refused() {
    let mut a = doc();
    a["parts"]["read"]["via"] = json!("nowhere");
    let line = only(&a, "via_without_endpoint", "read");
    assert!(line.contains("`nowhere`"), "{line}");
    // A part is no endpoint.
    a["parts"]["read"]["via"] = json!("model");
    only(&a, "via_without_endpoint", "read");
    // `via` on a part that is neither a tool nor a model is no setting of its block.
    let mut a = doc();
    a["parts"]["guard"]["via"] = json!("bridge");
    only(&a, "setting_unknown", "guard");
}

#[test]
fn a_sandbox_that_does_not_name_the_endpoint_its_part_reaches_is_refused() {
    let mut a = doc();
    a["parts"]["box"]["egress"] = json!(["bridge"]);
    let line = only(&a, "via_not_in_egress", "box");
    for name in ["`model-gateway`", "`worker`", "`model`"] {
        assert!(line.contains(name), "{name}: {line}");
    }
    // The bridge is reached over an ingress: it need not be named.
    a["parts"]["box"]["egress"] = json!(["model-gateway"]);
    assert_eq!(refused(&a), Vec::<(String, String)>::new());
    // A caller in no sandbox is not refused.
    a["parts"]["box"]["egress"] = json!(["bridge"]);
    a["parts"]["box"].as_object_mut().unwrap().remove("per");
    a["links"]
        .as_array_mut()
        .unwrap()
        .push(json!({"from": "worker", "to": "box", "carries": "call"}));
    assert!(
        !refused(&a).iter().any(|(r, _)| r == "via_not_in_egress"),
        "{:?}",
        refused(&a)
    );
}

#[test]
fn a_sandbox_secret_that_is_no_name_is_refused() {
    let mut a = doc();
    a["parts"]["box"]["secrets"] = json!(["Bridge_Token"]);
    let line = only(&a, "setting_invalid", "box");
    assert!(line.contains("setting `secrets`"), "{line}");
}

#[test]
fn best_yaml_writes_decision_kinds_then_endpoints_then_view() {
    let mut a =
        yaml("format: agenticspec-architecture/1\narchitecture: order\nparts: {}\nlinks: []");
    a["view"] = json!({"groups": []});
    a["endpoints"] = json!({"bridge": {}});
    a["decision_kinds"] = json!({"money": {"no_default": true}});
    let text = agenticspec_sim::best::yaml(&a).unwrap();
    let at = |k: &str| {
        text.find(&format!("\n{k}:"))
            .unwrap_or_else(|| panic!("{k}: {text}"))
    };
    assert!(at("decision_kinds") < at("endpoints"), "{text}");
    assert!(at("endpoints") < at("view"), "{text}");
}

#[test]
fn the_bundle_asks_egress_for_the_gateway_and_none_for_the_bridge() {
    let out = bundle(&fixture(), &binding()).unwrap_or_else(|r| panic!("{}: {}", r.code, r.detail));
    let b = yaml(out["bundle"].as_str().expect("the bundle is printed"));
    let units = b["units"].as_array().expect("units");
    let tools = ["read", "navigate", "edit", "observe", "run", "draft-commit"];
    for u in units {
        for p in u["parts"].as_array().unwrap() {
            assert!(!tools.contains(&p.as_str().unwrap()), "unit holds tool {p}");
        }
    }
    let unit = units
        .iter()
        .find(|u| u["parts"].as_array().unwrap().iter().any(|p| p == "worker"))
        .expect("a unit holds worker");
    assert!(
        unit["secrets"]
            .as_array()
            .unwrap()
            .iter()
            .any(|s| s == "bridge-token"),
        "{}",
        unit["secrets"]
    );
    let egress = unit["egress"].as_array().unwrap();
    assert!(
        egress.iter().any(|e| e["to"] == "model-gateway"),
        "{egress:?}"
    );
    assert!(!egress.iter().any(|e| e["to"] == "bridge"), "{egress:?}");
    assert!(
        !egress
            .iter()
            .any(|e| tools.contains(&e["to"].as_str().unwrap_or(""))),
        "{egress:?}"
    );
    assert!(
        b["contract"]["document"]["grants"].is_array(),
        "{}",
        b["contract"]["document"]
    );
}

#[test]
fn the_bundle_is_refused_without_the_gateway_egress_with_a_bridge_egress_and_without_the_secret() {
    let dir = scratch("sandbox-endpoints-bundle");
    let base = load_yaml(&binding()).unwrap();

    // Without the gateway's egress: the sandbox and the link to the model each ask for it.
    let mut b = base.clone();
    b["parts"]["worker"]
        .as_object_mut()
        .unwrap()
        .remove("egress");
    let r = bundle(&fixture(), &write(&dir, "no-egress.yaml", &b)).unwrap_err();
    assert_eq!(r.code, "not_admitted", "{}", r.detail);
    let findings: Vec<&str> = r.detail.split("; ").collect();
    assert!(
        findings.iter().any(|f| f.starts_with("egress_undeclared")
            && f.contains("box")
            && f.contains("model-gateway")),
        "{}",
        r.detail
    );
    assert!(
        findings.iter().any(|f| f.starts_with("egress_undeclared")
            && f.contains("worker -> model")
            && f.contains("model-gateway")),
        "{}",
        r.detail
    );

    // An egress to the bridge, which is reached over the ingress launch.
    let mut b = base.clone();
    b["parts"]["worker"]["egress"]
        .as_array_mut()
        .unwrap()
        .push(json!({"to": "bridge", "address": "bridge.example:443"}));
    let r = bundle(&fixture(), &write(&dir, "bridge-egress.yaml", &b)).unwrap_err();
    assert_eq!(r.code, "binding_invalid", "{}", r.detail);
    assert!(
        r.detail.contains("bridge") && r.detail.contains("launch"),
        "{}",
        r.detail
    );

    // Without the worker's secrets.
    let mut b = base.clone();
    b["parts"]["worker"]
        .as_object_mut()
        .unwrap()
        .remove("secrets");
    let r = bundle(&fixture(), &write(&dir, "no-secret.yaml", &b)).unwrap_err();
    assert_eq!(r.code, "not_admitted", "{}", r.detail);
    assert!(
        r.detail
            .split("; ")
            .any(|f| f.starts_with("secret_undeclared") && f.contains("bridge-token")),
        "{}",
        r.detail
    );

    // An address on an endpoint: refused by the check's rule, as `sim check` prints it.
    let mut a = doc();
    a["endpoints"]["model-gateway"]["address"] = json!("gateway.example:443");
    let arch = write(&dir, "addressed.yaml", &a);
    let r = bundle(&arch, &binding()).unwrap_err();
    assert_eq!(r.code, "architecture_refused", "{}", r.detail);
    let line = check(&a)[0].to_string();
    assert!(line.starts_with("endpoint_invalid"), "{line}");
    assert!(
        line.contains("model-gateway") && line.contains("`address`"),
        "{line}"
    );
    assert_eq!(r.detail, line);
    let r = sim_check(&arch).unwrap_err();
    assert_eq!(r.detail, line);
}

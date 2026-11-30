//! The unit kinds, shapes and roles of the copy of cloudspec's accepted list
//! (`bundles/cloudspec-accepts.yaml`): cloudspec maps a unit of kind `core`, `service`, `agent`
//! or `model`; an agent unit takes the shape `service`, `job` or `scheduled` (the last with a
//! five-field cron `schedule`); it refuses `job` and `scheduled` as unit kinds, has no `store`
//! unit, and knows the roles `agent-runtime`, `model-route:<name>`, `model-server`,
//! `operator-ui`, `control-plane-ui` and `ui` only. Admission against the copy refuses, before
//! translation, what cloudspec refuses, as `unit_not_hosted` naming the unit and the kind, shape
//! or role.

use super::common::{repo_root, scratch};
use agenticspec_sim::cli::{self, BundleOptions};
use agenticspec_sim::deploy::admit::Accepts;
use agenticspec_sim::doc::parse_yaml;
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

fn copy() -> PathBuf {
    repo_root().join("bundles/cloudspec-accepts.yaml")
}

fn set(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|s| (*s).to_owned()).collect()
}

/// A binding of `architecture` that refines the base of its refusing bindings (every
/// destination declared) with `extra`. The core runs a pinned image of the target's local store,
/// so it needs no `core-runtime` role.
fn binding(dir: &Path, architecture: &str, extra: &str) -> PathBuf {
    let base = repo_root().join(format!(
        "crates/agenticspec-sim/tests/cases/deploy/egress/{architecture}.yaml"
    ));
    let file = dir.join("b.yaml");
    std::fs::write(
        &file,
        format!(
            "format: agenticspec-binding/1\nbinding: kinds\narchitecture: {architecture}\nrefines: {}\ntarget: {{images: local}}\nruntimes:\n  core: {{image: agenticspec-core, tag: dev}}\n{extra}",
            base.display()
        ),
    )
    .unwrap();
    file
}

/// The copy with `edit` applied, written to `dir`.
fn copy_with(dir: &Path, edit: impl FnOnce(&mut Value)) -> PathBuf {
    let mut v = parse_yaml(&std::fs::read_to_string(copy()).unwrap()).unwrap();
    edit(&mut v);
    let file = dir.join("accepts.yaml");
    std::fs::write(&file, v.to_string()).unwrap();
    file
}

fn bundle_under(architecture: &str, binding: &Path, accepts: &Path) -> Result<Value, cli::Refusal> {
    Ok(parse_yaml(&bundle_text_under(architecture, binding, accepts)?).unwrap())
}

/// The text `deploy bundle` writes for `architecture` under `binding` against `accepts`.
fn bundle_text_under(
    architecture: &str,
    binding: &Path,
    accepts: &Path,
) -> Result<String, cli::Refusal> {
    let root = repo_root();
    let out = cli::deploy_bundle(&BundleOptions {
        architecture: &root.join(format!("architectures/{architecture}.yaml")),
        binding,
        out: None,
        ports: Some(&root.join("blocks/ports.json")),
        accepts: Some(accepts),
        kpis: Some(&root.join("kpis/catalogue.yaml")),
    })?;
    Ok(out["bundle"].as_str().unwrap().to_owned())
}

/// The findings of a `not_admitted` refusal.
fn findings(r: &cli::Refusal) -> Vec<String> {
    assert_eq!(r.code, "not_admitted", "{}", r.detail);
    r.detail.split("; ").map(str::to_owned).collect()
}

fn unit<'a>(v: &'a Value, name: &str) -> &'a Value {
    v["units"]
        .as_array()
        .unwrap()
        .iter()
        .find(|u| u["name"] == name)
        .unwrap_or_else(|| panic!("no unit {name}"))
}

fn coder() -> String {
    repo_root()
        .join("bundles/agents/coder.yaml")
        .display()
        .to_string()
}

const WORKSTATION_PARTS: &str = "  gateway: {state: service}\n  builds: {state: service}\ntransports: {question: a2a, order: a2a, model_call: http, claim: http}\n";

#[test]
fn the_copy_states_the_unit_kinds_shapes_and_roles_cloudspec_e5c5c62d_accepts() {
    let a = Accepts::load(&copy()).unwrap();
    assert_eq!(
        a.cloudspec_commit.as_deref(),
        Some("e5c5c62dc9533451b0500b69af6323748b282ce4")
    );
    assert_eq!(a.unit_kinds, set(&["core", "service", "agent", "model"]));
    assert_eq!(a.shapes, set(&["service", "job", "scheduled"]));
    assert_eq!(
        a.roles,
        set(&[
            "agent-runtime",
            "model-route",
            "model-server",
            "operator-ui",
            "control-plane-ui",
            "ui"
        ])
    );
}

#[test]
fn a_copy_without_shapes_is_unreadable() {
    let text = std::fs::read_to_string(copy()).unwrap();
    let without: String = text
        .lines()
        .filter(|l| !l.starts_with("shapes:"))
        .map(|l| format!("{l}\n"))
        .collect();
    let e = Accepts::parse(&without).unwrap_err();
    assert!(e.contains("shapes"), "{e}");
}

/// A job unit is written as an agent unit of shape `job`, which cloudspec maps; the core that
/// starts it needs `start-jobs`, which it does not.
#[test]
fn a_packing_with_a_job_unit_is_refused_start_jobs_on_the_core() {
    let dir = scratch("deploy-kinds-job");
    let file = binding(
        &dir,
        "workstation",
        &format!(
            "parts:\n  worker: {{agent: {}}}\n{WORKSTATION_PARTS}packing:\n  parts:\n    worker: {{shape: job}}\n",
            coder()
        ),
    );
    let r = bundle_under("workstation", &file, &copy()).unwrap_err();
    assert_eq!(
        findings(&r),
        ["unit_not_hosted: unit core: role start-jobs is not in the accepted list"]
    );
    // Against a list that holds the role, the job unit is an agent unit of shape job.
    let holds = copy_with(&dir, |v| {
        v["roles"].as_array_mut().unwrap().push(json!("start-jobs"))
    });
    let v = bundle_under("workstation", &file, &holds).unwrap_or_else(|r| panic!("{}", r.detail));
    let w = unit(&v, "worker");
    assert_eq!((&w["kind"], &w["shape"]), (&json!("agent"), &json!("job")));
    assert_eq!(
        unit(&v, "core")["roles"],
        json!(["model-route:frontier", "start-jobs"])
    );
}

/// A scheduled unit is an agent unit of shape `scheduled` with a five-field cron `schedule`:
/// admitted against the copy, refused against a copy without that shape.
#[test]
fn an_agent_unit_of_shape_scheduled_with_a_cron_schedule_is_admitted() {
    let dir = scratch("deploy-kinds-scheduled");
    let file = binding(
        &dir,
        "scheduled-loops",
        &format!(
            "parts:\n  sweeper: {{agent: {}}}\n  gateway: {{state: service}}\n  builds: {{state: service}}\ntransports: {{model_call: http, claim: http, question: a2a}}\npacking:\n  parts:\n    sweeper: {{schedule: \"0 2 * * *\"}}\n",
            repo_root().join("bundles/agents/sweeper.yaml").display()
        ),
    );
    let v =
        bundle_under("scheduled-loops", &file, &copy()).unwrap_or_else(|r| panic!("{}", r.detail));
    let s = unit(&v, "sweeper");
    assert_eq!(
        (&s["kind"], &s["shape"], &s["schedule"]),
        (&json!("agent"), &json!("scheduled"), &json!("0 2 * * *"))
    );
    let without = copy_with(&dir, |v| v["shapes"] = json!(["service", "job"]));
    let r = bundle_under("scheduled-loops", &file, &without).unwrap_err();
    assert_eq!(
        findings(&r),
        ["unit_not_hosted: unit sweeper: shape scheduled is not in the accepted list"]
    );
}

/// A unit the packing gives the kind `model` is admitted by `deploy bundle` and `deploy check`
/// against the copy, and its bundle runs it by the role `model-server`; against a copy without
/// that kind and role it is refused by both.
#[test]
fn a_model_unit_is_admitted_and_runs_by_the_role_model_server() {
    let dir = scratch("deploy-kinds-model");
    let file = binding(
        &dir,
        "workstation",
        &format!(
            "parts:\n  worker: {{agent: {}}}\n{WORKSTATION_PARTS}packing:\n  units:\n    - {{name: core, kind: core, parts: [box, builds, chat, gateway, operator, tree, worker]}}\n    - {{name: weights, kind: model, parts: [model]}}\n  external: [owner]\n",
            coder()
        ),
    );
    let text = bundle_text_under("workstation", &file, &copy())
        .unwrap_or_else(|r| panic!("{}: {}", r.code, r.detail));
    let v = parse_yaml(&text).unwrap();
    let w = unit(&v, "weights");
    assert_eq!(w["kind"], json!("model"));
    assert_eq!(w["code"], json!({ "role": "model-server" }));
    let written = dir.join("bundle.yaml");
    std::fs::write(&written, &text).unwrap();
    cli::deploy_check(&written, Some(&copy()))
        .unwrap_or_else(|r| panic!("{}: {}", r.code, r.detail));
    let without = copy_with(&dir, |v| {
        v["unit_kinds"] = json!(["core", "service", "agent"]);
        v["roles"]
            .as_array_mut()
            .unwrap()
            .retain(|r| r != "model-server");
    });
    let r = bundle_under("workstation", &file, &without).unwrap_err();
    assert_eq!(
        findings(&r),
        [
            "unit_not_hosted: unit weights: kind model is not in the accepted list",
            "unit_not_hosted: unit weights: role model-server is not in the accepted list",
        ]
    );
    let r = cli::deploy_check(&written, Some(&without)).unwrap_err();
    assert!(
        r.detail
            .contains("unit weights: kind model is not in the accepted list"),
        "{}: {}",
        r.code,
        r.detail
    );
}

/// A unit the packing gives the kind `store` is refused by its kind and by the role it needs.
#[test]
fn a_store_unit_is_refused_by_its_kind_and_role() {
    let dir = scratch("deploy-kinds-store");
    let file = binding(
        &dir,
        "workstation",
        &format!(
            "parts:\n  worker: {{agent: {}}}\n{WORKSTATION_PARTS}packing:\n  units:\n    - {{name: core, kind: core, parts: [box, chat, gateway, operator, tree, worker]}}\n    - {{name: slots, kind: store, parts: [builds]}}\n  external: [model, owner]\n",
            coder()
        ),
    );
    let r = bundle_under("workstation", &file, &copy()).unwrap_err();
    let f = findings(&r);
    for needle in [
        "unit_not_hosted: unit slots: kind store is not in the accepted list",
        "unit_not_hosted: unit slots: role store is not in the accepted list",
    ] {
        assert!(f.iter().any(|x| x == needle), "{needle} in {f:?}");
    }
}

/// A core or service unit the binding gives no image needs the role `core-runtime`, which
/// cloudspec does not hold.
#[test]
fn a_core_without_an_image_is_refused_core_runtime() {
    let dir = scratch("deploy-kinds-core-runtime");
    let base =
        repo_root().join("crates/agenticspec-sim/tests/cases/deploy/egress/workstation.yaml");
    let file = dir.join("b.yaml");
    std::fs::write(
        &file,
        format!(
            "format: agenticspec-binding/1\nbinding: kinds\narchitecture: workstation\nrefines: {}\nparts:\n{WORKSTATION_PARTS}",
            base.display()
        ),
    )
    .unwrap();
    let r = bundle_under("workstation", &file, &copy()).unwrap_err();
    assert_eq!(
        findings(&r),
        ["unit_not_hosted: unit core: role core-runtime is not in the accepted list"]
    );
}

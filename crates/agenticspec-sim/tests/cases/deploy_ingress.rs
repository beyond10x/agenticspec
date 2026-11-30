//! How the target serves Ingress objects, `target.ingress` of a binding: `none`, or
//! `{class: <name>}` with a class without whitespace. The binding check admits both forms and
//! refuses every other with one message; `deploy bundle` carries the key unchanged in the
//! bundle's binding document.

use super::common::{repo_root, scratch};
use agenticspec_sim::cli::{self, BundleOptions};
use agenticspec_sim::deploy::binding;
use agenticspec_sim::doc::{load_yaml, parse_yaml};
use serde_json::{Value, json};
use std::path::Path;

const REFUSAL: &str = "target: ingress is none or {class: <name>}";

fn workstation() -> Value {
    load_yaml(&repo_root().join("architectures/workstation.yaml")).unwrap()
}

fn with_ingress(ingress: Value) -> Value {
    json!({
        "format": "agenticspec-binding/1",
        "binding": "ingress",
        "architecture": "workstation",
        "target": { "ingress": ingress },
    })
}

#[test]
fn a_binding_names_the_ingress_of_its_target_as_none_or_a_class() {
    let arch = workstation();
    for ingress in [json!("none"), json!({ "class": "traefik" })] {
        let problems = binding::problems(&with_ingress(ingress.clone()), &arch);
        assert!(problems.is_empty(), "{ingress}: {problems:?}");
    }
}

#[test]
fn every_other_form_of_the_ingress_of_a_target_is_refused() {
    let arch = workstation();
    for ingress in [
        json!({}),
        json!({ "class": "" }),
        json!({ "class": 1 }),
        json!({ "class": "traefik", "port": 80 }),
        json!({ "class": "a b" }),
        json!("public"),
    ] {
        let problems = binding::problems(&with_ingress(ingress.clone()), &arch);
        assert_eq!(problems, vec![REFUSAL.to_owned()], "{ingress}");
    }
}

/// `deploy bundle` of the committed workstation under the committed operator-ui binding (its UI
/// units are the frontends a translator writes an Ingress for) refined by
/// `target: {ingress: <ingress>}`, written to `dir/bundle.yaml` and read back.
fn bundle_of(dir: &Path, ingress: &str) -> Value {
    let root = repo_root();
    let file = dir.join("b.yaml");
    std::fs::write(
        &file,
        format!(
            "format: agenticspec-binding/1\nbinding: operator-ui-ingress\narchitecture: workstation\nrefines: {}\ntarget: {{ingress: {ingress}}}\n",
            root.join("bundles/bindings/operator-ui.yaml").display()
        ),
    )
    .unwrap();
    let out = dir.join("bundle.yaml");
    cli::deploy_bundle(&BundleOptions {
        architecture: &root.join("architectures/workstation.yaml"),
        binding: &file,
        out: Some(&out),
        ports: Some(&root.join("blocks/ports.json")),
        accepts: Some(&root.join("bundles/cloudspec-accepts.yaml")),
        kpis: Some(&root.join("kpis/catalogue.yaml")),
    })
    .unwrap_or_else(|r| panic!("{}: {}", r.code, r.detail));
    parse_yaml(&std::fs::read_to_string(&out).unwrap()).unwrap()
}

#[test]
fn deploy_bundle_carries_the_ingress_of_the_target_unchanged() {
    let dir = scratch("deploy-target-ingress-class");
    let v = bundle_of(&dir, "{class: traefik}");
    let target = &v["binding"]["document"]["target"];
    assert_eq!(target["ingress"], json!({ "class": "traefik" }));
    // The rest of the base binding's target is kept.
    assert_eq!(target["network_policy"], "enforced");

    let dir = scratch("deploy-target-ingress-none");
    let v = bundle_of(&dir, "none");
    assert_eq!(v["binding"]["document"]["target"]["ingress"], "none");
}

//! The Interface ports of a unit (R124 to R127, the binding half): the unit that serves an export
//! of an ingress lists, under `ports`, each Interface port the export's protocol carries and the
//! ingress's interface uses (`http`: `architecture.read` with views, `architecture.command` and
//! `architecture.actions` with commands, `architecture.describe`; `event_stream`:
//! `architecture.feed` with feeds), each `{port, part, instances: 1, settings: {ingress,
//! protocol}}`; `deploy check` refuses a unit whose Interface ports are not those
//! (`unit_ports_mismatch`).

use super::common::{accepts_hosting_core_runtime, repo_root, scratch};
use agenticspec_sim::cli::{self, BundleOptions};
use agenticspec_sim::deploy::bundle;
use agenticspec_sim::doc::{load_yaml, parse_yaml};
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

const INTERFACE: [&str; 5] = [
    "architecture.actions",
    "architecture.command",
    "architecture.describe",
    "architecture.feed",
    "architecture.read",
];

/// A binding of the workstation that refines the base of its refusing bindings (every
/// destination declared, its tree mounted) with `extra`. The core runs a pinned image of the
/// target's local store: cloudspec runs no core runtime by role.
fn binding(dir: &Path, extra: &str) -> PathBuf {
    let base =
        repo_root().join("crates/agenticspec-sim/tests/cases/deploy/egress/workstation.yaml");
    let file = dir.join("b.yaml");
    std::fs::write(
        &file,
        format!(
            "format: agenticspec-binding/1\nbinding: interface\narchitecture: workstation\nrefines: {}\ntarget: {{images: local}}\nruntimes:\n  core: {{image: agenticspec-core, tag: dev}}\n{extra}",
            base.display()
        ),
    )
    .unwrap();
    file
}

/// The workstation with its `ingress` key set to `ingress`, written to `dir`.
fn workstation_with(dir: &Path, ingress: Value) -> PathBuf {
    let mut doc = load_yaml(&repo_root().join("architectures/workstation.yaml")).unwrap();
    doc["ingress"] = ingress;
    let file = dir.join("workstation.yaml");
    std::fs::write(&file, doc.to_string()).unwrap();
    file
}

/// `deploy bundle` of `architecture` under `binding`, parsed.
fn bundle_of(architecture: &Path, binding: &Path) -> Value {
    bundle_under(
        architecture,
        binding,
        &repo_root().join("bundles/cloudspec-accepts.yaml"),
    )
    .unwrap_or_else(|r| panic!("{}: {}", r.code, r.detail))
}

/// `deploy bundle` of `architecture` under `binding` against the accepted list in `accepts`.
fn bundle_under(
    architecture: &Path,
    binding: &Path,
    accepts: &Path,
) -> Result<Value, cli::Refusal> {
    let root = repo_root();
    let out = cli::deploy_bundle(&BundleOptions {
        architecture,
        binding,
        out: None,
        ports: Some(&root.join("blocks/ports.json")),
        accepts: Some(accepts),
        kpis: Some(&root.join("kpis/catalogue.yaml")),
    })?;
    Ok(parse_yaml(out["bundle"].as_str().unwrap()).unwrap())
}

fn workstation() -> PathBuf {
    repo_root().join("architectures/workstation.yaml")
}

fn unit<'a>(v: &'a Value, name: &str) -> &'a Value {
    v["units"]
        .as_array()
        .unwrap()
        .iter()
        .find(|u| u["name"] == name)
        .unwrap_or_else(|| panic!("no unit {name}"))
}

/// The Interface port entries of unit `name`, in the order the unit lists them.
fn interface_of(v: &Value, name: &str) -> Vec<Value> {
    unit(v, name)["ports"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|p| INTERFACE.contains(&p["port"].as_str().unwrap_or("")))
        .cloned()
        .collect()
}

fn entry(port: &str, part: &str, ingress: &str, protocol: &str) -> Value {
    json!({
        "port": port,
        "part": part,
        "instances": 1,
        "settings": { "ingress": ingress, "protocol": protocol },
    })
}

/// `v` changed by `edit`, its digest recomputed, through `deploy check`.
fn check_tampered(
    dir: &Path,
    v: &Value,
    edit: impl FnOnce(&mut Value),
) -> Result<(), cli::Refusal> {
    let mut v = v.clone();
    edit(&mut v);
    v["digest"] = json!(bundle::recompute(&v));
    let file = dir.join("bundle.yaml");
    std::fs::write(&file, bundle::write(&v)).unwrap();
    cli::deploy_check(
        &file,
        Some(&repo_root().join("bundles/cloudspec-accepts.yaml")),
    )
    .map(|_| ())
}

fn names(r: &cli::Refusal) -> BTreeSet<String> {
    assert_eq!(r.code, "not_admitted", "{}", r.detail);
    r.detail
        .split("; ")
        .map(|f| f.split(':').next().unwrap_or("").to_owned())
        .collect()
}

#[test]
fn the_core_unit_carries_the_interface_ports_of_the_default_operator_ingress() {
    let dir = scratch("deploy-interface-default");
    let v = bundle_of(&workstation(), &binding(&dir, ""));
    // http gives read, command, actions and describe; event_stream gives feed; ui, tool and the
    // metrics ingress's metrics_scrape give none.
    assert_eq!(
        interface_of(&v, "core"),
        vec![
            entry("architecture.actions", "control", "operator", "http"),
            entry("architecture.command", "control", "operator", "http"),
            entry("architecture.describe", "control", "operator", "http"),
            entry("architecture.feed", "control", "operator", "event_stream"),
            entry("architecture.read", "control", "operator", "http"),
        ]
    );
    // Sorted with the unit's other ports by part, then port.
    let ports = unit(&v, "core")["ports"].as_array().unwrap();
    let keys: Vec<(String, String)> = ports
        .iter()
        .map(|p| (p["part"].to_string(), p["port"].to_string()))
        .collect();
    let mut sorted = keys.clone();
    sorted.sort();
    assert_eq!(keys, sorted);
    // The committed fixture is built the same way.
    let fixture = load_yaml(&repo_root().join("bundles/workstation.local.yaml")).unwrap();
    assert_eq!(interface_of(&fixture, "core"), interface_of(&v, "core"));
}

#[test]
fn an_ingress_with_views_and_feeds_only_gives_no_command_port() {
    let dir = scratch("deploy-interface-views");
    let arch = workstation_with(
        &dir,
        json!({
            "board": {
                "audience": "owner",
                "authenticated": false,
                "interface": { "scope": "all", "views": true, "feeds": true },
                "exports": [{ "protocol": "http" }, { "protocol": "event_stream" }],
            },
        }),
    );
    let v = bundle_of(&arch, &binding(&dir, ""));
    let board: Vec<Value> = interface_of(&v, "core")
        .into_iter()
        .filter(|p| p["settings"]["ingress"] == "board")
        .collect();
    assert_eq!(
        board,
        vec![
            entry("architecture.describe", "control", "board", "http"),
            entry("architecture.feed", "control", "board", "event_stream"),
            entry("architecture.read", "control", "board", "http"),
        ]
    );
}

#[test]
fn an_export_served_by_a_part_of_another_unit_puts_its_ports_there() {
    let dir = scratch("deploy-interface-part");
    let agents = repo_root().join("bundles/agents");
    let file = binding(
        &dir,
        &format!(
            "transports: {{model_call: http, order: a2a, question: a2a, claim: http}}\nparts:\n  gateway: {{state: service, egress: [model]}}\n  builds: {{state: service}}\n  operator: {{agent: {}}}\n  worker: {{agent: {}}}\ningress:\n  operator:\n    exports:\n      http: {{part: gateway}}\npacking: {{strategy: by_part}}\n",
            agents.join("operator.yaml").display(),
            agents.join("coder.yaml").display()
        ),
    );
    // The gateway and the build pool are service units the binding gives no image: their role
    // `core-runtime` is not cloudspec's (`deploy_kinds`).
    let v = bundle_under(&workstation(), &file, &accepts_hosting_core_runtime())
        .unwrap_or_else(|r| panic!("{}: {}", r.code, r.detail));
    assert_eq!(
        interface_of(&v, "gateway"),
        vec![
            entry("architecture.actions", "gateway", "operator", "http"),
            entry("architecture.command", "gateway", "operator", "http"),
            entry("architecture.describe", "gateway", "operator", "http"),
            entry("architecture.read", "gateway", "operator", "http"),
        ]
    );
    assert_eq!(
        interface_of(&v, "core"),
        vec![entry(
            "architecture.feed",
            "control",
            "operator",
            "event_stream"
        )]
    );
    for u in ["operator", "worker", "builds"] {
        assert_eq!(interface_of(&v, u), Vec::<Value>::new(), "unit {u}");
    }
    let file = dir.join("bundle.yaml");
    std::fs::write(&file, bundle::write(&v)).unwrap();
    cli::deploy_check(&file, Some(&accepts_hosting_core_runtime()))
        .unwrap_or_else(|r| panic!("{}: {}", r.code, r.detail));
}

#[test]
fn deploy_check_refuses_a_unit_that_lost_or_gained_an_interface_port() {
    let dir = scratch("deploy-interface-check");
    let v = bundle_of(&workstation(), &binding(&dir, ""));
    check_tampered(&dir, &v, |_| {}).unwrap_or_else(|r| panic!("{}: {}", r.code, r.detail));
    let core = v["units"]
        .as_array()
        .unwrap()
        .iter()
        .position(|u| u["name"] == "core")
        .unwrap();
    let lost = check_tampered(&dir, &v, |v| {
        v["units"][core]["ports"]
            .as_array_mut()
            .unwrap()
            .retain(|p| p["port"] != "architecture.feed");
    })
    .unwrap_err();
    assert_eq!(
        names(&lost),
        BTreeSet::from(["unit_ports_mismatch".to_owned()]),
        "{}",
        lost.detail
    );
    assert!(
        lost.detail.contains("unit core") && lost.detail.contains("architecture.feed"),
        "{}",
        lost.detail
    );
    let gained = check_tampered(&dir, &v, |v| {
        v["units"][core]["ports"]
            .as_array_mut()
            .unwrap()
            .push(entry(
                "architecture.read",
                "control",
                "metrics",
                "metrics_scrape",
            ));
    })
    .unwrap_err();
    assert_eq!(
        names(&gained),
        BTreeSet::from(["unit_ports_mismatch".to_owned()]),
        "{}",
        gained.detail
    );
    assert!(
        gained.detail.contains("unit core") && gained.detail.contains("architecture.read"),
        "{}",
        gained.detail
    );
    assert!(bundle::CHECK_REFUSALS.contains(&"unit_ports_mismatch"));
}

#[test]
fn an_architecture_without_ingress_carries_no_interface_port() {
    let dir = scratch("deploy-interface-none");
    let arch = workstation_with(&dir, json!("none"));
    // Without an ingress no one answers the owner's question port
    // (`principal_port_without_ingress`): the operator asks its owner nothing here.
    let mut doc = load_yaml(&arch).unwrap();
    doc["links"]
        .as_array_mut()
        .unwrap()
        .retain(|l| !(l["from"] == "operator" && l["to"] == "owner"));
    std::fs::write(&arch, doc.to_string()).unwrap();
    let v = bundle_of(&arch, &binding(&dir, ""));
    for u in v["units"].as_array().unwrap() {
        let name = u["name"].as_str().unwrap();
        assert_eq!(interface_of(&v, name), Vec::<Value>::new(), "unit {name}");
    }
    assert_eq!(v["ingress"], json!([]));
}

#[test]
fn every_port_an_export_binds_is_an_interface_port_of_the_catalogue_and_each_is_bound() {
    use agenticspec_sim::contract::{ingress, ports};
    let catalogue: BTreeSet<&str> = ports::INTERFACE.iter().map(|i| i.name).collect();
    let bound: BTreeSet<&str> = ingress::INTERFACE_PORTS
        .iter()
        .map(|(_, _, p)| *p)
        .collect();
    assert_eq!(bound, catalogue);
    assert_eq!(catalogue, INTERFACE.into_iter().collect());
    for (protocol, kind, port) in ingress::INTERFACE_PORTS {
        let carried = ingress::carries(protocol).unwrap_or_else(|| panic!("{protocol}"));
        assert!(
            kind.is_none_or(|k| carried.contains(&k)),
            "{port} over {protocol}"
        );
    }
}

/// A binding that gives the core unit's part `chat` an `env` value `{served_names: host_port}` and
/// the operator `http` export a port.
const SERVED: &str = "parts:\n  chat:\n    env:\n      ALLOWED_HOSTS: {served_names: host_port}\ningress:\n  operator:\n    exports:\n      http: {port: 8080}\n";

/// The committed accepted list with `from` replaced by `to`, written to `dir`.
fn copy_with(dir: &Path, from: &str, to: &str) -> PathBuf {
    let text = std::fs::read_to_string(repo_root().join("bundles/cloudspec-accepts.yaml")).unwrap();
    let with = text.replace(from, to);
    assert_ne!(text, with, "{from}");
    let file = dir.join("accepts.yaml");
    std::fs::write(&file, with).unwrap();
    file
}

/// What the translator accepts of the interface slice: a bundle with Interface ports on a unit
/// and a served-names value in its environment is admitted by `deploy bundle` and by `deploy
/// check` against the committed copy.
#[test]
fn interface_ports_and_served_names_are_admitted_against_the_copy() {
    let dir = scratch("deploy-interface-copy");
    let v = bundle_of(&workstation(), &binding(&dir, SERVED));
    assert!(!interface_of(&v, "core").is_empty());
    assert!(
        unit(&v, "core")["config"]["env"]["ALLOWED_HOSTS"]
            .as_str()
            .is_some_and(|h| h.starts_with("core:")),
        "{}",
        unit(&v, "core")["config"]
    );
    check_tampered(&dir, &v, |_| {}).unwrap_or_else(|r| panic!("{}: {}", r.code, r.detail));
}

/// A copy that does not accept Interface ports refuses each unit that carries them, in `deploy
/// bundle` and in `deploy check`, as `unit_not_hosted`.
#[test]
fn a_copy_without_interface_ports_refuses_a_unit_that_lists_them() {
    let dir = scratch("deploy-interface-copy-none");
    let accepts = copy_with(&dir, "interface_ports: true", "interface_ports: false");
    let r = bundle_under(&workstation(), &binding(&dir, ""), &accepts).unwrap_err();
    assert_eq!(r.code, "not_admitted", "{}", r.detail);
    assert_eq!(names(&r), BTreeSet::from(["unit_not_hosted".to_owned()]));
    assert!(
        r.detail
            .contains("unit core: Interface ports is not in the accepted list"),
        "{}",
        r.detail
    );
    let v = bundle_of(&workstation(), &binding(&dir, ""));
    let file = dir.join("bundle.yaml");
    std::fs::write(&file, bundle::write(&v)).unwrap();
    let r = cli::deploy_check(&file, Some(&accepts)).unwrap_err();
    assert_eq!(names(&r), BTreeSet::from(["unit_not_hosted".to_owned()]));
    assert!(
        r.detail.contains("unit core: Interface ports"),
        "{}",
        r.detail
    );
}

/// A copy that does not hold the `served_names` form of `env` refuses the unit whose binding
/// gives it, naming the unit and the variable, in `deploy bundle` and in `deploy check`.
#[test]
fn a_copy_without_the_served_names_form_refuses_a_binding_that_gives_it() {
    let dir = scratch("deploy-interface-copy-env");
    let accepts = copy_with(&dir, "env_forms: [served_names]", "env_forms: []");
    let r = bundle_under(&workstation(), &binding(&dir, SERVED), &accepts).unwrap_err();
    assert_eq!(r.code, "not_admitted", "{}", r.detail);
    assert_eq!(names(&r), BTreeSet::from(["unit_not_hosted".to_owned()]));
    assert!(r.detail.contains("unit core: "), "{}", r.detail);
    assert!(r.detail.contains("env: ALLOWED_HOSTS"), "{}", r.detail);
    assert!(r.detail.contains("served_names"), "{}", r.detail);
    let v = bundle_of(&workstation(), &binding(&dir, SERVED));
    let file = dir.join("bundle.yaml");
    std::fs::write(&file, bundle::write(&v)).unwrap();
    let r = cli::deploy_check(&file, Some(&accepts)).unwrap_err();
    assert_eq!(names(&r), BTreeSet::from(["unit_not_hosted".to_owned()]));
    assert!(r.detail.contains("env: ALLOWED_HOSTS"), "{}", r.detail);
    // Without the form the same copy admits the binding.
    bundle_under(&workstation(), &binding(&dir, ""), &accepts)
        .unwrap_or_else(|r| panic!("{}: {}", r.code, r.detail));
}

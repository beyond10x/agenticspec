//! A binding names a nested module as one part (R164): `packing.external` and `units[].parts`
//! take the name of a nested architecture and expand it to its flattened parts, so a module
//! swapped for one with the same border needs no change of the binding. The fixture is under
//! `module_external/`: the architecture `ops.yaml` nests the module `work` (`work-a.yaml`, 9
//! parts; `work-b.yaml` has other inner parts and the same border), binding E (`external.yaml`)
//! and binding U (`units.yaml`) name the module, and `<binding>-a.yaml` and `<binding>-b.yaml`
//! write out the flattened parts of each module in the same place.

use super::common::{accepts_hosting_core_runtime, repo_root, scratch};
use agenticspec_sim::cli::{self, BundleOptions};
use agenticspec_sim::doc::{load_yaml, parse_yaml};
use serde_json::Value;
use std::path::{Path, PathBuf};

fn dir() -> PathBuf {
    repo_root().join("crates/agenticspec-sim/tests/cases/module_external")
}

/// The bundle `deploy bundle` writes for `architecture` under `binding`, or the refusal's code
/// and detail.
fn bundle(architecture: &Path, binding: &Path) -> Value {
    let root = repo_root();
    let accepts = accepts_hosting_core_runtime();
    let out = cli::deploy_bundle(&BundleOptions {
        architecture,
        binding,
        out: None,
        ports: Some(&root.join("blocks/ports.json")),
        accepts: Some(&accepts),
        kpis: Some(&root.join("kpis/catalogue.yaml")),
    })
    .unwrap_or_else(|r| panic!("{}: {}: {}", binding.display(), r.code, r.detail));
    parse_yaml(out["bundle"].as_str().expect("the bundle text")).unwrap()
}

fn packing_digest(architecture: &Path, binding: &str) -> String {
    let v = bundle(architecture, &dir().join(binding));
    v["packing"]["digest"]
        .as_str()
        .unwrap_or_else(|| panic!("{binding}: no packing digest in {v}"))
        .to_owned()
}

/// `ops.yaml` with `work-b.yaml` in place of `work-a.yaml`, its pin recomputed, in a scratch
/// directory beside a copy of `work-b.yaml`.
fn swapped() -> PathBuf {
    let d = scratch("module-external-swap");
    let b = std::fs::read(dir().join("work-b.yaml")).unwrap();
    std::fs::write(d.join("work-b.yaml"), &b).unwrap();
    let pin = |f: &str| agenticspec_sim::nest::digest(&load_yaml(&dir().join(f)).unwrap());
    let ops = std::fs::read_to_string(dir().join("ops.yaml")).unwrap();
    let swapped = ops
        .replace("ref: work-a.yaml", "ref: work-b.yaml")
        .replace(&pin("work-a.yaml"), &pin("work-b.yaml"));
    assert_ne!(swapped, ops, "the pin of work-a.yaml is in ops.yaml");
    let path = d.join("ops.yaml");
    std::fs::write(&path, swapped).unwrap();
    path
}

#[test]
fn an_external_module_name_packs_as_its_flattened_parts() {
    let ops = dir().join("ops.yaml");
    assert_eq!(
        packing_digest(&ops, "external.yaml"),
        packing_digest(&ops, "external-a.yaml")
    );
}

#[test]
fn a_module_name_in_a_unit_packs_as_its_flattened_parts() {
    let ops = dir().join("ops.yaml");
    assert_eq!(
        packing_digest(&ops, "units.yaml"),
        packing_digest(&ops, "units-a.yaml")
    );
}

#[test]
fn a_module_swapped_for_one_of_the_same_border_needs_no_change_of_the_binding() {
    let ops = swapped();
    for (binding, written_out) in [
        ("external.yaml", "external-b.yaml"),
        ("units.yaml", "units-b.yaml"),
    ] {
        assert_eq!(
            packing_digest(&ops, binding),
            packing_digest(&ops, written_out),
            "{binding}"
        );
    }
}

#[test]
fn the_bundle_carries_the_binding_as_written_with_the_module_name() {
    let ops = dir().join("ops.yaml");
    for binding in ["external.yaml", "units.yaml"] {
        let path = dir().join(binding);
        let v = bundle(&ops, &path);
        assert_eq!(
            v["binding"]["document"],
            load_yaml(&path).unwrap(),
            "{binding}"
        );
    }
}

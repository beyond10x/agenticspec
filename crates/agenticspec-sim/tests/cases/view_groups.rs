//! `sim check` and the `view:` key: a display group names parts of its own document, as the
//! derived UI reads it; a group naming a part the document does not have is refused with the
//! group and the part (`view_group_unknown_part`).

use super::common::{ARCH, repo_root, scratch, yaml};
use agenticspec_sim::cli::{self, CheckOptions};
use agenticspec_sim::nest;
use std::path::{Path, PathBuf};

/// `ARCH` with a `view:` key whose one group `people` names `parts`.
fn with_group(name: &str, parts: &str) -> PathBuf {
    let dir = scratch(&format!("view-groups-{name}"));
    let text = format!(
        "{ARCH}view:\n  groups:\n    - {{ name: people, label: People, parts: [{parts}] }}\n"
    );
    std::fs::write(dir.join("small.yaml"), text).unwrap();
    dir.join("small.yaml")
}

fn options(path: &Path) -> CheckOptions<'_> {
    CheckOptions {
        architecture: path,
        ports: None,
        kpis: None,
    }
}

#[test]
fn a_group_naming_a_missing_part_is_refused_with_the_group_and_the_part() {
    let path = with_group("missing", "owner, ownr");
    let r = cli::check(&path).unwrap_err();
    assert_eq!(r.code, "architecture_refused", "{r:?}");
    for word in ["view_group_unknown_part", "`people`", "`ownr`"] {
        assert!(r.detail.contains(word), "{word}: {}", r.detail);
    }
    assert!(!r.detail.contains("`owner`"), "{}", r.detail);

    let checked = cli::check_json(&options(&path)).unwrap();
    let refusal = checked.refusal.expect("check --json refuses the group");
    assert_eq!(refusal, r);
}

#[test]
fn a_group_naming_only_parts_of_the_document_checks() {
    let path = with_group("known", "owner, operator, worker");
    cli::check(&path).unwrap();
    let workstation = repo_root().join("architectures/workstation.yaml");
    assert!(yaml(&std::fs::read_to_string(&workstation).unwrap())["view"]["groups"].is_array());
    cli::check(&workstation).unwrap();
}

const INNER: &str = r#"
format: agenticspec-architecture/1
architecture: console
parts:
  steward: { block: agent, harness: coding }
  model:   { block: model, route: frontier }
links:
  - { from: steward, to: model, carries: model_call }
border: [steward]
view:
  groups:
    - { name: crew, parts: [INNER_PARTS] }
"#;

const OUTER: &str = r#"
format: agenticspec-architecture/1
architecture: team
parts:
  owner:   { block: principal, kind: human }
  console: { block: architecture, ref: console.yaml, digest: DIGEST }
  model:   { block: model, route: frontier }
links:
  - { from: owner, to: console.steward, carries: prompt }
  - { from: console.steward, to: owner, carries: question }
  - { from: console.steward, to: model, carries: model_call }
border: [console.steward]
view:
  groups:
    - { name: people, parts: [OUTER_PARTS] }
"#;

/// A team nesting a console, each document with one group.
fn nested(name: &str, outer: &str, inner: &str) -> PathBuf {
    let dir = scratch(&format!("view-groups-nested-{name}"));
    let inner = INNER.replace("INNER_PARTS", inner);
    std::fs::write(dir.join("console.yaml"), &inner).unwrap();
    let outer = OUTER
        .replace("OUTER_PARTS", outer)
        .replace("DIGEST", &nest::digest(&yaml(&inner)));
    std::fs::write(dir.join("team.yaml"), outer).unwrap();
    dir.join("team.yaml")
}

#[test]
fn a_group_names_the_parts_of_its_own_document_nested_or_not() {
    // The outer group may name the nested architecture part; the inner group its own parts.
    cli::check(&nested("ok", "owner, console", "steward, model")).unwrap();

    // A group of the nested document naming a part it does not have.
    let r = cli::check(&nested("inner", "owner", "steward, helper")).unwrap_err();
    assert_eq!(r.code, "architecture_refused", "{r:?}");
    for word in ["view_group_unknown_part", "`crew`", "`helper`", "`console`"] {
        assert!(r.detail.contains(word), "{word}: {}", r.detail);
    }

    // A flattened name is no part of the outer document: the derived UI does not place it.
    let r = cli::check(&nested("flat", "owner, console.steward", "steward")).unwrap_err();
    for word in ["view_group_unknown_part", "`people`", "`console.steward`"] {
        assert!(r.detail.contains(word), "{word}: {}", r.detail);
    }
}

//! The policy `module_link_cycles: refuse`: a cycle of links that runs through the borders of two
//! or more nested modules is refused by `sim check`, read over the flattened document grouped by
//! module. Without the policy, or for a chain of modules, the check accepts as before.

use super::common::{repo_root, scratch, yaml};
use agenticspec_sim::check::{GATE_KPIS, check};
use agenticspec_sim::{cli, nest};
use serde_json::json;
use std::path::{Path, PathBuf};

/// A module: a work inbox its workers take tasks from, on its border with the workers.
const MODULE: &str = r#"
format: agenticspec-architecture/1
architecture: module
parts:
  inbox:   { block: channel, kind: agent_message, distribution: queue }
  workers: { block: agent, harness: coding, count: 2 }
  model:   { block: model, route: frontier }
links:
  - { from: inbox, to: workers, carries: message }
  - { from: workers, to: model, carries: model_call }
border: [inbox, workers]
"#;

/// Two modules: `a`'s workers post to `b`'s inbox, and the links of `LINKS` are added.
const OUTER: &str = r#"
format: agenticspec-architecture/1
architecture: two-modules
parts:
  a: { block: architecture, ref: module.yaml, digest: DIGEST }
  b: { block: architecture, ref: module.yaml, digest: DIGEST }
  desk: { block: channel, kind: agent_message, distribution: queue }
links:
  - { from: a.workers, to: b.inbox, carries: message }
LINKS
POLICIES
"#;

/// `b`'s workers post to the desk, a part of the outer document.
const DESK: &str = "  - { from: b.workers, to: desk, carries: message }";

/// `b`'s workers post to the desk and back to `a`'s inbox: the cycle of the two modules.
const BACK: &str = "  - { from: b.workers, to: desk, carries: message }\n  - { from: b.workers, to: a.inbox, carries: message }";

const REFUSE: &str = "policies:\n  module_link_cycles: refuse";

fn write(test: &str, links: &str, policies: &str) -> PathBuf {
    let dir = scratch(&format!("module-link-cycles-{test}"));
    std::fs::write(dir.join("module.yaml"), MODULE).unwrap();
    let outer = OUTER
        .replace("DIGEST", &nest::digest(&yaml(MODULE)))
        .replace("LINKS", links)
        .replace("POLICIES", policies);
    std::fs::write(dir.join("outer.yaml"), outer).unwrap();
    dir.join("outer.yaml")
}

/// The rules and parts the check of the flattened document refuses.
fn refused(path: &Path) -> Vec<(String, String, String)> {
    let arch = nest::load(path).expect("the nested references resolve");
    check(&nest::flatten(&arch))
        .iter()
        .map(|r| (r.rule().to_string(), r.part().to_string(), r.to_string()))
        .collect()
}

#[test]
fn a_cycle_of_links_through_two_modules_is_refused_naming_both() {
    let path = write("refused", BACK, REFUSE);
    let got = refused(&path);
    assert_eq!(got.len(), 1, "{got:?}");
    let (rule, part, line) = &got[0];
    assert_eq!(rule, "module_link_cycles");
    assert_eq!(part, "a");
    assert!(
        line.contains("modules `a`, `b`"),
        "the refusal names both modules: {line}"
    );
    let err = cli::check(&path).unwrap_err();
    assert_eq!(err.code, "architecture_refused");
    assert!(
        err.detail.starts_with("module_link_cycles: part `a`"),
        "{}",
        err.detail
    );
}

#[test]
fn a_chain_of_modules_is_accepted_under_the_policy() {
    let path = write("chain", DESK, REFUSE);
    assert_eq!(refused(&path), Vec::<(String, String, String)>::new());
    assert!(cli::check(&path).is_ok());
}

#[test]
fn without_the_policy_the_cycle_is_accepted() {
    let path = write("no-policy", BACK, "");
    assert_eq!(refused(&path), Vec::<(String, String, String)>::new());
    let allow = write("allow", BACK, "policies:\n  module_link_cycles: allow");
    assert_eq!(refused(&allow), Vec::<(String, String, String)>::new());
}

#[test]
fn a_cycle_through_a_part_outside_the_modules_is_refused_too() {
    // b's workers post to the desk, the desk to a's inbox: a -> b -> desk -> a.
    let path = write(
        "via-desk",
        &format!("{DESK}\n  - {{ from: desk, to: a.inbox, carries: message }}"),
        REFUSE,
    );
    let rules: Vec<String> = refused(&path).into_iter().map(|(r, _, _)| r).collect();
    assert_eq!(rules, vec!["module_link_cycles"]);
}

#[test]
fn a_cycle_through_the_border_of_one_module_is_accepted() {
    // a's workers post to the desk, the desk back to a's inbox: one module's border only.
    let links = "  - { from: a.workers, to: desk, carries: message }\n  - { from: desk, to: a.inbox, carries: message }";
    let path = write("one-module", links, REFUSE);
    assert_eq!(refused(&path), Vec::<(String, String, String)>::new());
}

#[test]
fn another_value_of_the_policy_is_refused() {
    let path = write(
        "bad-value",
        DESK,
        "policies:\n  module_link_cycles: refused",
    );
    let got = refused(&path);
    assert_eq!(got.len(), 1, "{got:?}");
    assert_eq!(got[0].0, "setting_invalid");
    assert_eq!(got[0].1, "policies");
    assert!(got[0].2.contains("allow or refuse"), "{}", got[0].2);
}

#[test]
fn the_rule_is_a_gate_kpi_counted_by_check_json() {
    assert!(GATE_KPIS.contains(&"module_link_cycles"));
    let path = write("json", BACK, REFUSE);
    let checked = cli::check_json(&cli::CheckOptions {
        architecture: &path,
        ports: None,
        kpis: Some(&repo_root().join("kpis/catalogue.yaml")),
    })
    .unwrap();
    assert_eq!(checked.document["valid"], json!(false));
    assert_eq!(checked.document["counts"]["module_link_cycles"], json!(1));
    assert_eq!(checked.refusal.unwrap().code, "architecture_refused");
}

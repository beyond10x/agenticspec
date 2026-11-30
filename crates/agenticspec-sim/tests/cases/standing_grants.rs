//! A standing grant on an authority part (blocks/6-governance/authority.yaml, `Grant`): the
//! settings `act`, `condition`, `excludes` and `open_ended`, checked by `sim check` as the block
//! checks them. The condition is the typed `agentic.shared.Condition` a trigger's condition is, so
//! a condition written as a text is refused; an open-ended grant has no expiry, so it does not
//! also name `expires_after`.

use super::common::{ARCH, yaml};
use agenticspec_sim::check::check;
use serde_json::{Value, json};

/// The base document with a grant part `merges` that the owner holds and the worker acts under.
fn with_grant(grant: Value) -> Value {
    let mut a = yaml(ARCH);
    a["parts"]["merges"] = grant;
    let links = a["links"].as_array_mut().unwrap();
    links.push(json!({"from": "owner", "to": "merges", "carries": "grant"}));
    links.push(json!({"from": "merges", "to": "worker", "carries": "grant"}));
    a
}

/// The standing rule of an operations setup: merge in group-a while the pipeline runs, is
/// pending or succeeded, never group-a/x and never a draft, with no end date.
fn standing() -> Value {
    json!({
        "block": "authority",
        "kind": "grant",
        "action_class": "execute",
        "act": "merge",
        "scope": "group-a/*",
        "open_ended": true,
        "condition": {"any": [
            {"field": "pipeline", "op": "equal", "value": "running"},
            {"field": "pipeline", "op": "equal", "value": "pending"},
            {"field": "pipeline", "op": "Equal", "value": "succeeded"},
        ]},
        "excludes": ["group-a/x", "draft", "review-requested"],
    })
}

/// The refusals of `a` as (rule, part, setting).
fn refused(a: &Value) -> Vec<(String, String, String)> {
    check(a)
        .iter()
        .map(|r| {
            let line = r.to_string();
            let setting = line
                .split_once("setting `")
                .and_then(|(_, rest)| rest.split('`').next())
                .unwrap_or_default()
                .to_string();
            (r.rule().to_string(), r.part().to_string(), setting)
        })
        .collect()
}

fn invalid(setting: &str) -> Vec<(String, String, String)> {
    vec![(
        "setting_invalid".to_string(),
        "merges".to_string(),
        setting.to_string(),
    )]
}

#[test]
fn an_open_ended_grant_with_a_typed_condition_checks() {
    assert_eq!(refused(&with_grant(standing())), vec![]);
}

#[test]
fn a_grant_condition_written_as_text_is_refused() {
    let mut g = standing();
    g["condition"] = json!("pipeline in [running, pending, succeeded]");
    assert_eq!(refused(&with_grant(g)), invalid("condition"));
}

#[test]
fn a_grant_condition_is_checked_as_a_trigger_condition_is() {
    for bad in [
        json!({}),
        json!({"all": [{"field": "pipeline", "op": "matches", "value": "run"}]}),
        json!({"all": [{"field": "pipeline", "op": "defined", "value": "x"}]}),
        json!({"all": [{"op": "equal", "value": "x"}]}),
    ] {
        let mut g = standing();
        g["condition"] = bad.clone();
        assert_eq!(refused(&with_grant(g)), invalid("condition"), "{bad}");
    }
}

#[test]
fn an_act_is_one_the_block_declares() {
    for act in [
        "commit", "push", "merge", "tag", "release", "post", "other", "Merge",
    ] {
        let mut g = standing();
        g["act"] = json!(act);
        assert_eq!(refused(&with_grant(g)), vec![], "act {act}");
    }
    let mut g = standing();
    g["act"] = json!("deploy");
    assert_eq!(refused(&with_grant(g)), invalid("act"));
}

#[test]
fn excludes_are_a_list_of_names() {
    for bad in [json!("draft"), json!([]), json!(["draft", ""])] {
        let mut g = standing();
        g["excludes"] = bad.clone();
        assert_eq!(refused(&with_grant(g)), invalid("excludes"), "{bad}");
    }
}

#[test]
fn an_open_ended_grant_names_no_expiry() {
    let mut g = standing();
    g["expires_after"] = json!("24h");
    assert_eq!(refused(&with_grant(g.clone())), invalid("open_ended"));
    // A grant that is not open-ended may name its expiry.
    g["open_ended"] = json!(false);
    assert_eq!(refused(&with_grant(g)), vec![]);
    let mut g = standing();
    g["open_ended"] = json!("forever");
    assert_eq!(refused(&with_grant(g)), invalid("open_ended"));
}

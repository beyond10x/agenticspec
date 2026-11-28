//! A field whose type is a declared type links to that type's row in the Types table.

use crate::{generated_with_fixture, root};
use std::collections::BTreeSet;

/// The table row of `field` under its section on a generated page: the line that starts with
/// the field's code span.
fn row<'a>(page: &'a str, field: &str) -> &'a str {
    let key = format!("| `{field}` |");
    page.lines()
        .find(|l| l.starts_with(&key))
        .unwrap_or_else(|| panic!("a row for {field}"))
}

#[test]
fn a_field_of_an_enum_of_the_same_block_links_to_its_row() {
    let g = generated_with_fixture();
    let page = &g.files["docs/blocks/6-governance/authority.md"];
    let r = row(page, "owner_kind");
    assert!(
        r.contains("[`BudgetOwnerKind`](#type-budgetownerkind)"),
        "{r}"
    );
    assert!(
        page.contains("<Anchor id=\"type-budgetownerkind\" />"),
        "the Types row carries the anchor"
    );
}

#[test]
fn a_field_of_a_shared_type_links_to_the_page_of_shared() {
    let g = generated_with_fixture();
    let page = &g.files["docs/blocks/6-governance/authority.md"];
    let r = row(page, "budget_id");
    assert!(
        r.contains("[`BudgetId`](../0-foundation/shared.md#type-budgetid)"),
        "{r}"
    );
    let shared = &g.files["docs/blocks/0-foundation/shared.md"];
    assert!(shared.contains("<Anchor id=\"type-budgetid\" />"));
}

#[test]
fn a_record_and_a_list_of_records_link_their_type() {
    let g = generated_with_fixture();
    let page = &g.files["docs/blocks/4-agent/agent.md"];
    let budget = row(page, "budget");
    assert!(
        budget.contains("[`BudgetLimits`](#type-budgetlimits)"),
        "{budget}"
    );
    let models = row(page, "models");
    assert!(
        models.contains("`list of` [`ModelBinding`](#type-modelbinding)"),
        "{models}"
    );
    let optional = row(
        &g.files["docs/blocks/6-governance/authority.md"],
        "supersedes",
    );
    assert!(
        optional.contains("`optional` [`GrantId`](../0-foundation/shared.md#type-grantid)"),
        "{optional}"
    );
}

#[test]
fn a_builtin_type_stays_plain() {
    let g = generated_with_fixture();
    let page = &g.files["docs/blocks/6-governance/authority.md"];
    let r = row(page, "owner_id");
    assert!(r.contains("| `uuid` |"), "{r}");
    assert!(!r.contains("]("), "{r}");
}

#[test]
fn the_types_table_links_the_types_inside_a_record_and_a_union() {
    let g = generated_with_fixture();
    let page = &g.files["docs/blocks/4-agent/agent.md"];
    let line = page
        .lines()
        .find(|l| l.contains("<Anchor id=\"type-modelbinding\" />"))
        .expect("the ModelBinding row");
    assert!(line.contains("[ModelUse](#type-modeluse)"), "{line}");
    assert!(line.contains("[ModelTarget](#type-modeltarget)"), "{line}");
}

/// Every link to `#type-...` of a generated block page names an anchor that exists on the page it
/// points at, and no page declares one anchor twice.
#[test]
fn every_type_link_names_an_anchor_that_exists() {
    let g = generated_with_fixture();
    let _ = root();
    let mut checked = 0;
    for (path, text) in &g.files {
        if !(path.starts_with("docs/blocks/") || path.starts_with("docs/packs/")) {
            continue;
        }
        let mut seen = BTreeSet::new();
        for id in anchors(text) {
            assert!(seen.insert(id.clone()), "{path} declares {id} twice");
        }
        for target in links(text) {
            let (file, anchor) = target.split_once('#').expect("a type link has an anchor");
            let dest = if file.is_empty() {
                path.clone()
            } else {
                resolve(path, file)
            };
            let page = g
                .files
                .get(&dest)
                .unwrap_or_else(|| panic!("{path} links {target}: no page {dest}"));
            assert!(
                anchors(page).contains(&anchor.to_string()),
                "{path} links {target}: {dest} has no anchor {anchor}"
            );
            checked += 1;
        }
    }
    assert!(
        checked > 100,
        "the pages hold many type links, got {checked}"
    );
}

/// The pages use `<Anchor>` without an import, so the site's MDX vocabulary must provide it.
#[test]
fn the_site_provides_the_anchor_component() {
    let vocabulary = std::fs::read_to_string(root().join("website/src/theme/MDXComponents.tsx"))
        .expect("the site's MDX vocabulary");
    assert!(
        vocabulary.lines().any(|l| l.trim() == "Anchor,"),
        "website/src/theme/MDXComponents.tsx lists Anchor"
    );
    let component =
        std::fs::read_to_string(root().join("website/src/components/blocks/Anchor.tsx"))
            .expect("the Anchor component");
    assert!(
        component.contains("collectAnchor"),
        "Anchor tells the build its id"
    );
}

/// The targets of every `](...#type-...)` in `text`.
fn links(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(at) = rest.find("](") {
        rest = &rest[at + 2..];
        let end = rest.find(')').unwrap_or(rest.len());
        let target = &rest[..end];
        if target.contains("#type-") {
            out.push(target.to_string());
        }
    }
    out
}

/// The `id` of every `<Anchor id="...">` in `text`. Docusaurus collects an anchor only from a
/// heading, a list item, a details block, a `Link` with an `id` or a component that says so (the
/// site's `Anchor`): MDX maps no raw `<a id>` or `<span id>` to a component, and the build then
/// reports every link to one as a broken anchor.
fn anchors(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(at) = rest.find("<Anchor id=\"") {
        rest = &rest[at + 12..];
        let end = rest.find('"').expect("a closed id");
        out.push(rest[..end].to_string());
    }
    out
}

/// `file` relative to the directory of `from`, as a path in the generated file map.
fn resolve(from: &str, file: &str) -> String {
    let mut parts: Vec<&str> = from.split('/').collect();
    parts.pop();
    for seg in file.split('/') {
        match seg {
            ".." => {
                parts.pop();
            }
            "." => {}
            s => parts.push(s),
        }
    }
    parts.join("/")
}

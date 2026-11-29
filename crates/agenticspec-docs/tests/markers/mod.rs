//! The markers of the specification's source files stay out of the pages (SUF-021): a reader
//! meets "Not specified yet:" where the source says `UNMAPPED:`, and no id of a planning list the
//! site does not publish ("consumer gap G15").

use crate::generated_with_fixture;

#[test]
fn no_block_page_shows_an_unmapped_marker_or_a_consumer_gap_id() {
    let g = generated_with_fixture();
    let mut found = Vec::new();
    for (path, text) in g
        .files
        .iter()
        .filter(|(p, _)| p.starts_with("docs/blocks/"))
    {
        for (n, line) in text.lines().enumerate() {
            if line.contains("UNMAPPED") || line.contains("consumer gap G") {
                found.push(format!("{path}:{}", n + 1));
            }
        }
    }
    assert!(found.is_empty(), "markers on the pages: {found:?}");
}

#[test]
fn an_unmapped_rule_reads_not_specified_yet_in_its_cell() {
    let g = generated_with_fixture();
    let page = &g.files["docs/blocks/6-governance/authority.md"];
    let row = page
        .lines()
        .find(|l| l.starts_with("| `condition` |"))
        .expect("the condition row of the authority page");
    assert!(
        row.contains("**Not specified yet:** its grammar and who evaluates it are not stated;"),
        "{row}"
    );
}

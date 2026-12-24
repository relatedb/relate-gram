//! The guard of ADR-007 section 2.4, kept as a test (ADR-016 section 2.2): every named node kind of
//! the pinned `tree-sitter-gram` is one that gram-frame's lowering has been checked against.
//!
//! gram-frame ignores a node kind it does not match, so a kind that a newer grammar adds would be
//! dropped without a diagnostic. The grammar is pinned to one exact version; this test fails when the
//! pin moves to a grammar with a kind that is not listed, and the person bumping it decides how the
//! kind is read (and lists it).

use std::collections::BTreeSet;

/// The kinds gram-frame 0.1.10 reads to build rows, properties, values, arrows, labels or provenance.
const READ: &[&str] = &[
    "annotated_pattern",
    "annotations",
    "array",
    "bidirectional_arrow",
    "boolean_literal",
    "decimal",
    "double_quoted_name",
    "doc_comment",
    "gram_pattern",
    "hexadecimal",
    "identified_annotation",
    "integer",
    "labels",
    "left_arrow",
    "map",
    "map_entry",
    "measurement",
    "node_pattern",
    "octal",
    "pattern_reference",
    "property_annotation",
    "quoted_name",
    "range",
    "record",
    "record_property",
    "relationship_pattern",
    "right_arrow",
    "string_content",
    "string_literal",
    "subject_pattern",
    "subject_pattern_elements",
    "symbol",
    "tagged_string",
    "undirected_arrow",
];

/// The kinds that are ignored on purpose, because they carry no element.
const IGNORED: &[&str] = &["comment"];

fn named_kinds() -> BTreeSet<String> {
    let mut kinds = BTreeSet::new();
    let mut last = None;
    for line in tree_sitter_gram::NODE_TYPES.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix("\"type\": \"") {
            last = rest.split('"').next().map(String::from);
        } else if line.starts_with("\"named\": true") {
            kinds.extend(last.take());
        }
    }
    kinds
}

#[test]
fn every_named_node_kind_of_the_grammar_is_accounted_for() {
    let accounted: BTreeSet<String> = READ.iter().chain(IGNORED).map(|s| s.to_string()).collect();
    let kinds = named_kinds();
    assert!(
        kinds.len() > 20,
        "the node kinds were not read from the grammar"
    );
    let new: Vec<_> = kinds.difference(&accounted).collect();
    assert!(
        new.is_empty(),
        "tree-sitter-gram has node kinds that gram-frame has not been checked against: {new:?}. Decide \
         how each is read (a row rule or a diagnostic), then list it in READ or IGNORED."
    );
}

#[test]
fn the_list_has_no_kind_the_grammar_lacks() {
    let kinds = named_kinds();
    let stale: Vec<_> = READ
        .iter()
        .chain(IGNORED)
        .filter(|k| !kinds.contains(**k))
        .collect();
    assert!(
        stale.is_empty(),
        "listed kinds the grammar no longer has: {stale:?}"
    );
}

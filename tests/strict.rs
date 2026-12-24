//! `check_set`: several inputs checked as one identifier space (ADR-020).
use relate_gram::diagnostics::code;
use relate_gram::settings::LoadSettings;
use relate_gram::{check_set, Input, SetOptions, SetReport};

fn run(inputs: &[(&str, &str)], require_ids: bool) -> SetReport {
    let list: Vec<Input> = inputs
        .iter()
        .map(|(n, t)| Input {
            name: n,
            bytes: t.as_bytes(),
        })
        .collect();
    check_set(
        &list,
        &LoadSettings::default(),
        &SetOptions {
            require_ids,
            ..SetOptions::default()
        },
    )
    .expect("accepted")
}

/// (input index, code, line) of every diagnostic.
fn found(r: &SetReport) -> Vec<(usize, &'static str, usize)> {
    r.diagnostics
        .iter()
        .map(|d| {
            (
                d.input,
                d.diagnostic.code,
                d.diagnostic.span.map_or(0, |s| s.line),
            )
        })
        .collect()
}

#[test]
fn a_node_defined_in_another_input_is_not_undefined() {
    let r = run(
        &[("a.gram", "(a:P)\n(b:P)"), ("b.gram", "(a)-[:KNOWS]->(b)")],
        false,
    );
    assert!(r.diagnostics.is_empty(), "{:?}", r.diagnostics);
}

#[test]
fn a_node_defined_nowhere_is_an_error_at_its_reference() {
    let r = run(
        &[
            ("a.gram", "(a:P {name: \"a\"})"),
            ("b.gram", "(a)-[:KNOWS]->(b)"),
        ],
        false,
    );
    assert_eq!(found(&r), vec![(1, code::ID_UNDEFINED_REFERENCE, 1)]);
    assert!(r.has_errors());
    assert!(r.diagnostics[0].diagnostic.message.contains("`b`"));
}

#[test]
fn each_undefined_node_is_reported_once_per_input_in_position_order() {
    let r = run(&[("a.gram", "(a)-[:R]->(b)\n(b)-[:R]->(a)")], false);
    assert_eq!(
        found(&r),
        vec![
            (0, code::ID_UNDEFINED_REFERENCE, 1),
            (0, code::ID_UNDEFINED_REFERENCE, 1)
        ]
    );
}

#[test]
fn a_node_defined_in_two_inputs_names_both_places() {
    let r = run(&[("a.gram", "(a:P)"), ("b.gram", "\n(a:P)")], false);
    assert_eq!(found(&r), vec![(1, code::ID_DUPLICATE_DEFINITION, 2)]);
    assert!(r.diagnostics[0].diagnostic.message.contains("a.gram:1:"));
}

#[test]
fn an_identifier_used_as_both_kinds_across_inputs_is_a_conflict() {
    let r = run(
        &[("a.gram", "(x:P)"), ("b.gram", "(a:P)-[x:R]->(a)")],
        false,
    );
    let codes: Vec<_> = found(&r).into_iter().map(|(i, c, _)| (i, c)).collect();
    assert_eq!(codes, vec![(1, code::ID_KIND_CONFLICT)]);
    assert!(r.diagnostics[0].diagnostic.message.contains("a.gram"));
}

#[test]
fn a_relationship_defined_in_one_input_and_referenced_in_another_is_valid() {
    let r = run(
        &[
            ("a.gram", "(a:P)\n(b:P)\n(a)-[r:KNOWS]->(b)"),
            ("b.gram", "(a)-[r]->(b)"),
        ],
        false,
    );
    assert!(r.diagnostics.is_empty(), "{:?}", r.diagnostics);
}

#[test]
fn a_reference_to_a_relationship_with_other_endpoints_is_an_error() {
    let r = run(
        &[
            ("a.gram", "(a:P)\n(b:P)\n(a)-[r:KNOWS]->(b)"),
            ("b.gram", "(b)-[r]->(a)"),
        ],
        false,
    );
    assert_eq!(found(&r), vec![(1, code::ID_ENDPOINTS_DIFFER, 1)]);
}

#[test]
fn a_relationship_defined_nowhere_is_an_error() {
    let r = run(
        &[("a.gram", "(a:P)\n(b:P)"), ("b.gram", "(a)-[r]->(b)")],
        false,
    );
    assert_eq!(found(&r), vec![(1, code::ID_REL_NEVER_DEFINED, 1)]);
}

#[test]
fn a_relationship_defined_in_two_inputs_is_a_duplicate() {
    let r = run(
        &[
            ("a.gram", "(a:P)\n(b:P)\n(a)-[r:KNOWS]->(b)"),
            ("b.gram", "(a)-[r:KNOWS]->(b)"),
        ],
        false,
    );
    assert_eq!(found(&r), vec![(1, code::ID_DUPLICATE_DEFINITION, 1)]);
}

#[test]
fn require_ids_reports_anonymous_elements() {
    let text = "(a:P)\n(:P {n: 1})\n(a)-[:R]->(a)";
    let r = run(&[("a.gram", text)], true);
    assert_eq!(
        found(&r),
        vec![(0, code::ID_MISSING, 2), (0, code::ID_MISSING, 3)]
    );
    let r = run(&[("a.gram", text)], false);
    assert!(r.diagnostics.is_empty(), "{:?}", r.diagnostics);
}

#[test]
fn diagnostics_are_ordered_by_input_then_position() {
    let r = run(
        &[
            ("a.gram", "(a:P)"),
            ("b.gram", "(c)-[:R]->(d)"),
            ("c.gram", "(a:P)\n(e)-[:R]->(f)"),
        ],
        false,
    );
    let order: Vec<(usize, usize)> = found(&r).into_iter().map(|(i, _, l)| (i, l)).collect();
    let mut sorted = order.clone();
    sorted.sort();
    assert_eq!(order, sorted);
    assert!(order.len() >= 5, "{order:?}");
}

#[test]
fn a_syntax_error_in_one_input_does_not_stop_the_others() {
    let r = run(
        &[("a.gram", "(a:P"), ("b.gram", "(c:P)\n(d)-[:R]->(c)")],
        false,
    );
    let f = found(&r);
    assert!(f
        .iter()
        .any(|(i, c, _)| *i == 0 && *c == code::PARSE_MISSING || *c == code::PARSE_ERROR));
    assert!(f.contains(&(1, code::ID_UNDEFINED_REFERENCE, 2)), "{f:?}");
}

#[test]
fn identity_properties_are_refused() {
    let settings = LoadSettings {
        node_id_property: Some("email".into()),
        ..LoadSettings::default()
    };
    let list = [Input {
        name: "a.gram",
        bytes: b"(a:P)",
    }];
    assert!(check_set(&list, &settings, &SetOptions::default()).is_err());
    let settings = LoadSettings {
        relationship_id_property: Some("uid".into()),
        ..LoadSettings::default()
    };
    assert!(check_set(&list, &settings, &SetOptions::default()).is_err());
}

#[test]
fn the_kind_in_a_file_name_is_checked_as_in_a_load() {
    let r = run(&[("w1.rel.gram", "(a:P)")], false);
    assert_eq!(found(&r).len(), 1);
    assert_eq!(r.diagnostics[0].diagnostic.code, code::FILE_KIND);
}

#[test]
fn an_empty_input_contributes_nothing() {
    let r = run(&[("a.gram", ""), ("b.gram", "(a:P)")], false);
    assert!(r.diagnostics.is_empty(), "{:?}", r.diagnostics);
}

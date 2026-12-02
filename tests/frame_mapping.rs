//! The mapping of gram-frame diagnostics to relate-gram codes (ADR-016 section 2.2).
//!
//! `every_frame_code_is_listed` has no wildcard arm, so a gram-frame release that adds a code does not
//! compile here until the code is listed and mapped.

mod common;

use gram_frame::Code;
use relate_gram::check;
use relate_gram::diagnostics::code;
use relate_gram::settings::LoadSettings;

/// What relate-gram reports for each gram-frame code, and an input that triggers it.
fn mapping(c: Code) -> (&'static str, &'static [u8]) {
    match c {
        Code::SyntaxError => (code::PARSE_ERROR, b"(a)) (b)"),
        Code::MissingToken => (code::PARSE_MISSING, b"(a {k: })"),
        Code::DuplicateKey => (code::KEY_DUPLICATE, b"(a {k: 1, k: 2})"),
        Code::DuplicateDefinition => (code::ID_DUPLICATE_DEFINITION, b"(a:L)\n(a:M)"),
        Code::EndpointConflict => (code::ID_ENDPOINTS_DIFFER, b"(a)-[r:R]->(b)\n(a)-[r]->(c)"),
        Code::ContainmentCycle => (code::ID_KIND_CONFLICT, b"(a)-[a:R]->(b)"),
        // A bare identifier among the members of a pattern is pattern notation.
        Code::UnresolvedMember => (code::CONSTRUCT_SUBJECT_PATTERN, b"[x | y]"),
        // Relate's own rule: a reference-only node is a warning, found from the rows.
        Code::UnresolvedReference => (code::ID_REFERENCE_ONLY, b"(a)-[:R]->(b)"),
        // A value gram-value rejects drops its element in gram-frame; relate-gram never accepts
        // it silently.
        Code::InvalidValue => (code::CONSTRUCT_UNSUPPORTED, b"(a {t: ```true\nx\n```})"),
    }
}

#[test]
fn every_frame_code_is_listed() {
    for c in [
        Code::SyntaxError,
        Code::MissingToken,
        Code::DuplicateKey,
        Code::DuplicateDefinition,
        Code::EndpointConflict,
        Code::ContainmentCycle,
        Code::UnresolvedMember,
        Code::UnresolvedReference,
        Code::InvalidValue,
    ] {
        let (want, input) = mapping(c);
        let report = check(input, &LoadSettings::default());
        let got: Vec<&str> = report.diagnostics.iter().map(|d| d.code).collect();
        assert!(
            got.contains(&want),
            "gram-frame code `{c}` should be reported as `{want}`, got {got:?} for {:?}",
            String::from_utf8_lossy(input)
        );
    }
}

#[test]
fn a_pattern_with_unresolved_members_is_one_construct_error() {
    let report = check(b"[x | y]", &LoadSettings::default());
    let errors: Vec<_> = report.diagnostics.iter().filter(|d| d.is_error()).collect();
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert_eq!(errors[0].code, code::CONSTRUCT_SUBJECT_PATTERN);
}

#[test]
fn a_rejected_value_is_reported_at_the_value() {
    let report = check(b"(a {t: ```true\nx\n```})", &LoadSettings::default());
    let d = report
        .diagnostics
        .iter()
        .find(|d| d.code == code::CONSTRUCT_UNSUPPORTED)
        .expect("the value is reported");
    let s = d.span.unwrap();
    assert_eq!((s.line, s.column, s.start), (1, 8, 7));
}

#[test]
fn the_cap_applies_to_the_combined_errors_and_the_total_counts_all() {
    let mut input = String::new();
    for i in 0..5 {
        input.push_str(&format!("(n{i}:A)\n(n{i}:B)\n"));
    }
    let settings = LoadSettings {
        max_diagnostics: 2,
        ..Default::default()
    };
    let (_db, mut conn) = common::fresh_db();
    let failure = relate_gram::load(&mut conn, input.as_bytes(), &settings).unwrap_err();
    assert_eq!(failure.total, 5);
    assert_eq!(failure.diagnostics.len(), 2);
    let lines: Vec<usize> = failure
        .diagnostics
        .iter()
        .map(|d| d.span.unwrap().line)
        .collect();
    assert_eq!(lines, [2, 4], "the first errors in source order");
}

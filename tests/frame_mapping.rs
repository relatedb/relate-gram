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
fn mapping(c: Code) -> (&'static str, Vec<u8>) {
    let (code, input): (&'static str, &[u8]) = match c {
        Code::SyntaxError => (code::PARSE_ERROR, b"(a)) (b)"),
        Code::MissingToken => (code::PARSE_MISSING, b"(a {k: })"),
        Code::DuplicateKey => (code::KEY_DUPLICATE, b"(a {k: 1, k: 2})"),
        Code::DuplicateDefinition => (code::ID_DUPLICATE_DEFINITION, b"(a:L)\n(a:M)"),
        Code::EndpointConflict => (code::ID_ENDPOINTS_DIFFER, b"(a)-[r:R]->(b)\n(a)-[r]->(c)"),
        Code::ContainmentCycle => (code::ID_KIND_CONFLICT, b"(a)-[a:R]->(b)"),
        // A bare identifier among the members of a pattern is pattern notation.
        Code::UnresolvedMember => (code::CONSTRUCT_SUBJECT_PATTERN, b"[x | y]"),
        // Relate's own rule: a node that is only referenced is not reported by `check`; `load`
        // warns, and the strict check of a stored graph errors. See the test below.
        Code::UnresolvedReference => return (code::ID_REFERENCE_ONLY, Vec::new()),
        // A value gram-value rejects drops its element in gram-frame; relate-gram never accepts
        // it silently.
        Code::InvalidValue => (code::CONSTRUCT_UNSUPPORTED, b"(a {t: ```true\nx\n```})"),
        // gram-frame refuses a pattern nested past 256 levels; the input is built below.
        Code::NestingTooDeep => {
            return (
                code::CONSTRUCT_UNSUPPORTED,
                format!("{}(c){}", "[ | ".repeat(257), " ]".repeat(257)).into_bytes(),
            )
        }
    };
    (code, input.to_vec())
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
        Code::NestingTooDeep,
    ] {
        let (want, input) = mapping(c);
        if input.is_empty() {
            continue;
        }
        let report = check(&input, &LoadSettings::default());
        let got: Vec<&str> = report.diagnostics.iter().map(|d| d.code).collect();
        assert!(
            got.contains(&want),
            "gram-frame code `{c}` should be reported as `{want}`, got {got:?} for {:?}",
            String::from_utf8_lossy(&input)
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

fn conflict_at(input: &[u8]) -> (usize, usize, usize) {
    let report = check(input, &LoadSettings::default());
    let d = report
        .diagnostics
        .iter()
        .find(|d| d.code == code::ID_KIND_CONFLICT)
        .expect("a kind conflict");
    let s = d.span.unwrap();
    (s.line, s.column, s.end - s.start)
}

#[test]
fn a_kind_conflict_on_a_left_arrow_is_reported_at_the_endpoint_written() {
    // `r` is a relationship, then written as the right-hand node of a left arrow.
    assert_eq!(conflict_at(b"(a)-[r:S]->(b)\n(a)<-[:S]-(r)"), (2, 12, 1));
}

#[test]
fn a_kind_conflict_covers_a_quoted_endpoint_whole() {
    assert_eq!(conflict_at(b"(a)-[r:S]->(b)\n(a)-[:S]->(`r`)"), (2, 12, 3));
}

#[test]
fn a_bare_reference_before_a_definition_keeps_first_appearance_order() {
    let (_db, mut conn) = common::fresh_db();
    relate_gram::load(&mut conn, b"(a)\n(b:B)\n(a:A)", &LoadSettings::default()).unwrap();
    let rows = common::run(&mut conn, "MATCH (n) RETURN labels(n)[0] ORDER BY id(n)");
    let got: Vec<String> = rows.iter().map(|r| common::fmt_value(&r[0])).collect();
    assert_eq!(got, ["\"A\"", "\"B\""]);
}

#[test]
fn an_unresolved_reference_is_not_reported_by_check() {
    let report = check(b"(a)-[:R]->(b)", &LoadSettings::default());
    assert!(report.diagnostics.is_empty(), "{:?}", report.diagnostics);
}

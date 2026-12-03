//! Spec 006 T002, read through gram-frame (spec 009): a case file reads as a header record, then
//! labeled nodes (ADR-015 section 2.2).
#[path = "conformance/mod.rs"]
mod conformance;
use conformance::gramread::parse_gram_with_header;
use gram_value::Value;

#[test]
fn a_case_file_reads_as_a_header_and_expectation_nodes() {
    let text = "/** why */\n{requires: [], settings: {tags: \"error\"}}\n(:Error {code: \"rel.no-type\", line: 2, column: 4, offset: 31})\n";
    let (header, patterns) = parse_gram_with_header(text).expect("parses");
    let header = header.expect("a header record");
    assert!(matches!(header.get("requires"), Some(Value::Array(a)) if a.is_empty()));
    assert!(matches!(header.get("settings"), Some(Value::Map(_))));
    assert_eq!(patterns.len(), 1);
    let s = &patterns[0].value;
    assert!(s.labels.contains("Error"));
    assert_eq!(s.properties.get("line"), Some(&Value::Integer(2)));
}

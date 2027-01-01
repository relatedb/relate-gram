//! The multiline and lines formats, their writer, the drift check (ADR-021, spec 015).
use relate::Database;
use relate_gram::canonical::{drift, normalize, OutputForm, TextFormat};
use relate_gram::fix::{fix, FixOptions};
use relate_gram::settings::{ExportSettings, LoadSettings};
use std::process::{Command, Output};

const GRAPH: &str = "\
(ada:Person:Admin {name: Ada, age: 36, tags: [x, y]})
(grace:Person {born: 1906, name: \"Grace Hopper\"})
(empty {})
(ada)-[`ada~k7m2q4x`:KNOWS {since: 2001}]->(grace)
";

fn canon(src: &str) -> String {
    normalize(src.as_bytes(), OutputForm::Multiline).expect("canonical")
}

fn db_with(src: &str) -> relate::Connection {
    let db = Database::open(":memory:").unwrap();
    let mut conn = db.connect().unwrap();
    relate_gram::load(&mut conn, src.as_bytes(), &LoadSettings::default()).expect("load");
    // Keep the database alive with the connection.
    std::mem::forget(db);
    conn
}

fn export(conn: &mut relate::Connection, form: OutputForm) -> String {
    let settings = ExportSettings {
        form,
        ..ExportSettings::default()
    };
    relate_gram::export(conn, &settings).expect("export")
}

fn sorted_lines(text: &str) -> Vec<String> {
    let mut v: Vec<String> = text.lines().map(str::to_string).collect();
    v.sort();
    v
}

#[test]
fn an_element_is_one_property_per_line_in_byte_order() {
    let text = canon(GRAPH);
    assert_eq!(
        text,
        "\
(ada:Admin:Person {
  age: 36,
  name: Ada,
  tags: [x, y],
})

(ada)-[`ada~k7m2q4x`:KNOWS {
  since: 2001,
}]->(grace)

(empty {})

(grace:Person {
  born: 1906,
  name: \"Grace Hopper\",
})
"
    );
}

#[test]
fn writing_twice_gives_the_same_bytes() {
    let once = canon(GRAPH);
    assert_eq!(canon(&once), once);
}

#[test]
fn the_text_parses_to_the_graph_it_was_written_from() {
    let mut a = db_with(GRAPH);
    let mut b = db_with(&canon(GRAPH));
    assert_eq!(
        sorted_lines(&export(&mut a, OutputForm::Interchange)),
        sorted_lines(&export(&mut b, OutputForm::Interchange))
    );
}

#[test]
fn a_database_and_a_file_give_the_same_text() {
    let mut conn = db_with(GRAPH);
    assert_eq!(export(&mut conn, OutputForm::Multiline), canon(GRAPH));
    assert_eq!(
        export(&mut conn, OutputForm::Lines),
        normalize(GRAPH.as_bytes(), OutputForm::Lines).unwrap()
    );
}

#[test]
fn one_property_changed_is_one_line_changed() {
    let before = canon(GRAPH);
    let after = canon(&GRAPH.replace("age: 36", "age: 37"));
    let changed = before
        .lines()
        .zip(after.lines())
        .filter(|(a, b)| a != b)
        .count();
    assert_eq!(before.lines().count(), after.lines().count());
    assert_eq!(changed, 1);
}

#[test]
fn the_stream_is_the_same_elements_one_per_line() {
    let stream = normalize(GRAPH.as_bytes(), OutputForm::Lines).unwrap();
    assert_eq!(
        stream,
        "\
(ada:Admin:Person {age: 36, name: Ada, tags: [x, y]})
(ada)-[`ada~k7m2q4x`:KNOWS {since: 2001}]->(grace)
(empty {})
(grace:Person {born: 1906, name: \"Grace Hopper\"})
"
    );
    let mut a = db_with(&stream);
    let mut b = db_with(GRAPH);
    assert_eq!(
        sorted_lines(&export(&mut a, OutputForm::Interchange)),
        sorted_lines(&export(&mut b, OutputForm::Interchange))
    );
}

#[test]
fn a_reference_stays_a_reference_and_a_definition_a_definition() {
    let text = canon("(a)\n(b {})\n(c:L)\n");
    assert_eq!(text, "(a)\n\n(b {})\n\n(c:L)\n");
}

#[test]
fn a_relationship_end_that_is_only_referenced_is_not_a_statement() {
    let text = canon("(a {})\n(a)-[r:T]->(b)\n");
    assert_eq!(text, "(a {})\n\n(a)-[r:T]->(b)\n");
}

#[test]
fn a_path_through_an_anonymous_node_is_one_unit() {
    let text = canon("(a {})\n(b {})\n(a)-[:R]->(:N {x: 1})-[:S]->(b)\n");
    assert_eq!(
        text,
        "(a {})\n\n(b {})\n\n(a)-[:R]->(:N {\n  x: 1,\n})-[:S]->(b)\n"
    );
    assert_eq!(canon(&text), text);
}

#[test]
fn a_path_through_identified_nodes_is_written_as_separate_relationships() {
    let text = canon("(a {})\n(b {})\n(c {})\n(a)-[r:R]->(b)-[s:S]->(c)\n");
    assert_eq!(
        text,
        "(a {})\n\n(b {})\n\n(c {})\n\n(a)-[r:R]->(b)\n\n(b)-[s:S]->(c)\n"
    );
}

#[test]
fn a_left_arrow_is_written_to_the_right() {
    assert_eq!(
        canon("(a {})\n(b {})\n(a)<-[r:R]-(b)\n"),
        "(a {})\n\n(b {})\n\n(b)-[r:R]->(a)\n"
    );
}

#[test]
fn embeddings_come_after_the_other_properties() {
    let text = canon("(a {zz: 1, v: embedding`f32:AAAAAAAAgD8=`, b: 2})\n");
    let keys: Vec<&str> = text
        .lines()
        .filter_map(|l| l.trim_start_matches([' ', ',']).split(':').next())
        .collect();
    assert_eq!(&keys[1..4], ["b", "zz", "v"], "{text}");
}

#[test]
fn a_record_comes_first_with_kind_first() {
    let text = canon("{ z: 1, kind: property-graph, a: 2 }\n(a {})\n");
    assert!(text.starts_with("{\n  kind: property-graph,\n  a: 2,\n  z: 1,\n}\n\n(a {})\n"));
}

#[test]
fn comments_move_with_the_text_next_to_them() {
    assert_eq!(
        canon("// b\n(b)\n(a {x: 1, // x\n}) // a\n// end\n"),
        "// a\n(a {\n  // x\n  x: 1,\n})\n\n// b\n(b)\n\n// end\n"
    );
}

#[test]
fn an_empty_file_stays_empty_and_a_syntax_error_has_no_text() {
    assert_eq!(canon(""), "");
    assert!(normalize(b"(a", OutputForm::Multiline).is_err());
}

#[test]
fn drift_names_the_first_line_and_the_line_expected() {
    let d = drift(b"(a {x: 1})\n", TextFormat::Multiline).expect("drift");
    assert_eq!(d.code, "format.drift");
    assert!(
        d.message.contains("line 1 should be `(a {`"),
        "{}",
        d.message
    );
    assert_eq!(
        drift(canon("(a {x: 1})").as_bytes(), TextFormat::Multiline).map(|d| d.code),
        None
    );
    assert!(
        drift(b"(a", TextFormat::Multiline).is_none(),
        "a syntax error is reported as itself, not as drift"
    );
}

#[test]
fn fix_writes_the_canonical_text_only_when_asked() {
    let src = "(b {y: 2, x: 1}) // c\n(a {})\n";
    let plain = fix(
        src.as_bytes(),
        &LoadSettings::default(),
        &FixOptions::default(),
    )
    .unwrap();
    assert_eq!(plain.text, src.as_bytes());
    let o = FixOptions {
        format: Some(TextFormat::Multiline),
        ..FixOptions::default()
    };
    let out = fix(src.as_bytes(), &LoadSettings::default(), &o).unwrap();
    assert_eq!(String::from_utf8(out.text.clone()).unwrap(), canon(src));
    assert_eq!(out.applied.last().unwrap().code, "format.drift");
    let again = fix(&out.text, &LoadSettings::default(), &o).unwrap();
    assert!(again.applied.is_empty());
}

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_relate-gram"))
        .args(args)
        .output()
        .unwrap()
}

fn scratch(name: &str, body: &str) -> String {
    let dir = std::env::temp_dir().join(format!("relate-gram-canon-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("g.gram");
    std::fs::write(&path, body).unwrap();
    path.to_str().unwrap().to_string()
}

#[test]
fn the_command_checks_normalizes_and_rejects_bad_combinations() {
    let drifting = scratch("drift", "(a {x: 1})\n");
    let o = run(&["check", "--format", "multiline", &drifting]);
    assert_eq!(o.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&o.stderr).contains("format.drift"));
    let o = run(&["check", &drifting]);
    assert_eq!(
        o.status.code(),
        Some(0),
        "without the option nothing changes"
    );

    let o = run(&["normalize", "--format", "multiline", &drifting]);
    assert_eq!(String::from_utf8_lossy(&o.stdout), "(a {\n  x: 1,\n})\n");
    let good = scratch("good", &String::from_utf8_lossy(&o.stdout));
    assert_eq!(
        run(&["check", "--format", "multiline", &good])
            .status
            .code(),
        Some(0)
    );
    assert_eq!(
        run(&["check", "--format", "multiline", "--join", &good])
            .status
            .code(),
        Some(0)
    );
    assert_eq!(
        run(&["check", "--format", "multiline", "--join", &drifting])
            .status
            .code(),
        Some(1)
    );

    let o = run(&["normalize", "--lines", &good]);
    assert_eq!(String::from_utf8_lossy(&o.stdout), "(a {x: 1})\n");

    assert_eq!(
        run(&["normalize", "--format", "multiline", "--lines", &good])
            .status
            .code(),
        Some(2)
    );
    // `--lines` is `--format lines` on every command that takes a format.
    assert_eq!(run(&["check", "--lines", &good]).status.code(), Some(1));
    assert_eq!(run(&["load", "--lines", &good]).status.code(), Some(2));
    assert_eq!(
        run(&["check", "--format", "tall", &good]).status.code(),
        Some(2)
    );
    assert_eq!(
        run(&[
            "normalize",
            "--format",
            "multiline",
            "--extension",
            "annotations",
            &good
        ])
        .status
        .code(),
        Some(2)
    );
}

#[test]
fn the_command_fixes_into_the_lines_format() {
    let source = "// who\n(b {y: 2, x: 1})\n(a {})\n";
    for flags in [&["--format", "lines"][..], &["--lines"][..]] {
        let path = scratch("fix-lines", source);
        let mut args = vec!["fix"];
        args.extend_from_slice(flags);
        args.extend_from_slice(&[&path, "-o", "-"]);
        let o = run(&args);
        assert_eq!(o.status.code(), Some(0), "{flags:?}");
        assert_eq!(
            String::from_utf8_lossy(&o.stdout),
            "(a {})\n// who\n(b {x: 1, y: 2})\n",
            "{flags:?}"
        );
    }
}

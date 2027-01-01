//! The `sum`, `merge` and `part` commands and the one-header-record rule (ADR-024, ADR-020
//! section 8, spec 018). The results themselves are in `conformance/`; these tests cover what
//! needs files and directories.
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn run(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_relate-gram"))
        .args(args)
        .current_dir(dir)
        .env("XDG_CONFIG_HOME", dir.join(".config"))
        .env("HOME", dir)
        .env_remove("RELATE_GRAM_WRITER")
        .env_remove("RELATE_GRAM_COUNTER")
        .output()
        .unwrap()
}

fn text(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
}

fn scratch(name: &str) -> PathBuf {
    let dir =
        std::env::temp_dir().join(format!("relate-gram-compose-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn put(dir: &Path, name: &str, body: &str) {
    let path = dir.join(name);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).unwrap();
    }
    std::fs::write(path, body).unwrap();
}

fn read(dir: &Path, name: &str) -> String {
    std::fs::read_to_string(dir.join(name)).unwrap()
}

/// Every element has an identifier of the storage shape.
const STORED: &str = "{name: \"people\"}\n(ada:P {name: \"Ada\"})\n(bo:P)\n(cy:P)\n\
                      (ada)-[`ada~k1`:KNOWS]->(bo)\n(cy)-[`cy~k1`:KNOWS {since: 1}]->(ada)\n";

fn ok(o: &Output) {
    assert_eq!(o.status.code(), Some(0), "{}", text(&o.stderr));
}

#[test]
fn part_then_merge_gives_the_graph_again_and_the_directory_checks() {
    let d = scratch("part");
    put(&d, "g.gram", STORED);
    let made = run(&d, &["part", "g.gram", "--files", "4", "-o", "out"]);
    ok(&made);
    assert!(made.stdout.is_empty(), "{}", text(&made.stdout));
    assert!(text(&made.stderr).contains("out: wrote "));
    ok(&run(&d, &["check", "out"]));
    let back = run(&d, &["merge", "out"]);
    ok(&back);
    let whole = run(&d, &["normalize", "--format", "multiline", "g.gram"]);
    let kindless = text(&back.stdout).replace("  kind: \"property-graph\",\n", "");
    assert_eq!(kindless, text(&whole.stdout));
    ok(&run(&d, &["sum", "out", "-o", "sum.gram"]));
    assert_eq!(read(&d, "sum.gram"), text(&back.stdout));
}

#[test]
fn part_replaces_an_earlier_layout_and_refuses_other_directories() {
    let d = scratch("replace");
    put(&d, "g.gram", STORED);
    ok(&run(&d, &["part", "g.gram", "--files", "4", "-o", "out"]));
    ok(&run(&d, &["part", "g.gram", "--files", "1", "-o", "out"]));
    ok(&run(&d, &["check", "out"]));
    put(&d, "other/notes.txt", "keep me\n");
    let o = run(&d, &["part", "g.gram", "-o", "other"]);
    assert_eq!(o.status.code(), Some(2));
    assert!(!d.join("other/root.gram").exists());
}

#[test]
fn nothing_is_written_when_there_are_errors() {
    let d = scratch("errors");
    put(&d, "a.gram", "(a {})\n(a)-[r:T]->(a)\n");
    put(&d, "b.gram", "(r {})\n");
    put(&d, "out.gram", "before\n");
    let o = run(&d, &["merge", "a.gram", "b.gram", "-o", "out.gram"]);
    assert_eq!(o.status.code(), Some(2));
    assert!(text(&o.stderr).contains("id.kind-conflict"));
    assert_eq!(read(&d, "out.gram"), "before\n");
}

/// The `relate-gram` lines of a message, as argument lists.
fn commands(stderr: &str) -> Vec<Vec<String>> {
    stderr
        .lines()
        .filter_map(|l| l.strip_prefix("    relate-gram "))
        .map(|l| l.split(' ').map(str::to_string).collect())
        .collect()
}

#[test]
fn a_second_header_record_is_refused_and_the_printed_commands_repair_it() {
    let d = scratch("header");
    put(&d, "g/a.gram", "{name: \"one\"}\n(a {})\n(a)-[:T]->(b)\n");
    put(&d, "g/b.gram", "{name: \"two\"}\n(b {})\n");
    for args in [
        vec!["check", "g"],
        vec!["check", "--join", "g"],
        vec!["load", "g", "--db", "db"],
        vec!["normalize", "g"],
        vec!["normalize", "--format", "multiline", "g"],
    ] {
        let o = run(&d, &args);
        // `check` answers no; the other commands cannot do what was asked.
        let status = if args[0] == "check" { 1 } else { 2 };
        assert_eq!(o.status.code(), Some(status), "{args:?}");
        assert!(
            text(&o.stderr).contains("file.duplicate-record"),
            "{args:?}"
        );
    }
    let o = run(&d, &["check", "g"]);
    let steps = commands(&text(&o.stderr));
    let names: Vec<&str> = steps.iter().map(|s| s[0].as_str()).collect();
    assert_eq!(names, ["merge", "identify", "part"]);
    for mut step in steps {
        step.iter_mut()
            .filter(|a| *a == "NEWDIR")
            .for_each(|a| *a = "new".to_string());
        let args: Vec<&str> = step.iter().map(String::as_str).collect();
        ok(&run(&d, &args));
    }
    assert!(read(&d, "new/root.gram").contains("name: \"two\""));
}

#[test]
fn one_header_record_may_be_in_any_file() {
    let d = scratch("later");
    put(&d, "g/a.gram", "(a {})\n");
    put(&d, "g/b.gram", "// about\n{name: \"late\"}\n(b {})\n");
    ok(&run(&d, &["check", "g"]));
    ok(&run(&d, &["load", "g", "--db", "db"]));
    ok(&run(&d, &["normalize", "g"]));
    let o = run(&d, &["normalize", "--format", "multiline", "g"]);
    ok(&o);
    assert!(text(&o.stdout).starts_with("// about\n{\n  name: \"late\",\n}\n"));
}

#[test]
fn a_record_in_a_partition_file_is_a_second_record() {
    let d = scratch("partition");
    put(&d, "g.gram", STORED);
    ok(&run(&d, &["part", "g.gram", "--files", "1", "-o", "out"]));
    let body = read(&d, "out/p0.gram");
    put(&d, "out/p0.gram", &format!("{{name: \"x\"}}\n{body}"));
    for args in [
        vec!["check", "out"],
        vec!["merge", "out"],
        vec!["identify", "out"],
    ] {
        let o = run(&d, &args);
        assert_ne!(o.status.code(), Some(0), "{args:?}");
        assert!(
            text(&o.stderr).contains("file.duplicate-record"),
            "{args:?}"
        );
    }
}

#[test]
fn options_that_do_not_apply_are_usage_errors() {
    let d = scratch("usage");
    put(&d, "a.gram", "(a {})\n");
    for args in [
        vec!["sum"],
        vec!["part", "a.gram"],
        vec!["merge", "a.gram", "--db", "db"],
        vec!["merge", "a.gram", "--extension", "annotations"],
        vec!["sum", "a.gram", "--node-id-property", "name"],
        vec!["merge", "a.gram", "--files", "4"],
    ] {
        assert_eq!(run(&d, &args).status.code(), Some(2), "{args:?}");
    }
}

#[test]
fn a_header_after_a_documentation_comment_is_found() {
    let d = scratch("doc-comment");
    put(&d, "g/a.gram", "(a {})\n");
    put(
        &d,
        "g/b.gram",
        "/** the graph */\n// about\n{name: \"late\"}\n(b {})\n",
    );
    ok(&run(&d, &["check", "g"]));
    ok(&run(&d, &["load", "g", "--db", "db"]));
    ok(&run(&d, &["normalize", "g"]));
}

#[test]
fn the_header_keys_of_a_layout_root_follow_the_value_rules() {
    let d = scratch("root-values");
    put(
        &d,
        "g/root.gram",
        "{kind: \"composite-property-graph\", files: 1, partition: \"sha256\", v: {k: 1}}\n",
    );
    put(&d, "g/p0.gram", "(a {})\n");
    for args in [
        vec!["check", "g"],
        vec!["check", "--join", "g"],
        vec!["load", "g", "--db", "db"],
        vec!["normalize", "g"],
        vec!["merge", "g"],
        vec!["sum", "g"],
        vec!["part", "g", "-o", "out"],
        vec!["identify", "g"],
    ] {
        let o = run(&d, &args);
        assert_ne!(o.status.code(), Some(0), "{args:?}");
        assert!(text(&o.stderr).contains("value.map"), "{args:?}");
    }
    assert!(!d.join("out").exists());
}

#[test]
fn part_refuses_a_count_that_is_not_a_power_of_two() {
    use relate_gram::compose::{part, Source};
    let source = Source {
        files: vec![relate_gram::strict::Input {
            name: "g.gram",
            bytes: b"(a {})\n",
        }],
        root: None,
    };
    assert!(part(&source, &Default::default(), 3).is_err());
}

#[test]
fn renaming_takes_the_next_free_counter_past_a_run_of_taken_ones() {
    let d = scratch("counters");
    let run_of: String = (2..2000).map(|n| format!("(`x#{n}` {{}})\n")).collect();
    put(&d, "a.gram", &format!("(x {{}})\n{run_of}"));
    ok(&run(&d, &["sum", "a.gram", "a.gram", "-o", "out.gram"]));
    let out = read(&d, "out.gram");
    assert!(out.contains("(`x#3998` {})"), "the last new name");
    assert!(!out.contains("x#3999"));
    ok(&run(&d, &["check", "--join", "out.gram"]));
}

#[test]
fn a_reserved_key_in_a_layout_root_is_refused_as_in_any_file() {
    let d = scratch("root-keys");
    put(
        &d,
        "g/root.gram",
        "{kind: \"composite-property-graph\", files: 1, partition: \"sha256\", `@x`: 1}\n",
    );
    put(&d, "g/p0.gram", "(a {})\n");
    for args in [vec!["check", "g"], vec!["merge", "g"]] {
        let o = run(&d, &args);
        let status = if args[0] == "check" { 1 } else { 2 };
        assert_eq!(o.status.code(), Some(status), "{args:?}");
        assert!(
            text(&o.stderr).contains("key.reserved"),
            "{}",
            text(&o.stderr)
        );
    }
}

#[test]
fn a_root_file_that_does_not_parse_is_an_error() {
    use relate_gram::compose::{merge, Source};
    let root = b"{kind: composite-property-graph, files: 4, partition: sha256}\n(a\n";
    let source = Source {
        files: Vec::new(),
        root: Some(relate_gram::Input {
            name: "root.gram",
            bytes: root,
        }),
    };
    let done = merge(&[source], &Default::default()).unwrap();
    assert!(done.has_errors());
    assert!(done.text.is_none());
}

fn file(name: &'static str, text: &'static str) -> relate_gram::Input<'static> {
    relate_gram::Input {
        name,
        bytes: text.as_bytes(),
    }
}

#[test]
fn a_syntax_error_is_reported_when_no_diagnostics_are_wanted() {
    use relate_gram::compose::{merge, Source};
    let zero = relate_gram::settings::LoadSettings {
        max_diagnostics: 0,
        ..Default::default()
    };
    let one = |f| Source {
        files: vec![f],
        root: None,
    };
    let inputs = [one(file("a", "(a:A)\n")), one(file("b", "(b:B\n"))];
    let done = merge(&inputs, &zero).unwrap();
    assert!(done.has_errors());
    assert!(done.text.is_none());
    assert!(relate_gram::check(b"(b:B\n", &zero).has_errors());
}

#[test]
fn an_identifier_with_a_backtick_is_found_in_another_file() {
    use relate_gram::compose::{sum, Source};
    let directory = Source {
        files: vec![
            file("d/x.gram", "(a)-[`r\\`x`]->(b)\n"),
            file("d/y.gram", "(a)-[`r\\`x`:T]->(b)\n(a:A)\n(b:B)\n"),
        ],
        root: None,
    };
    let done = sum(&[directory], &Default::default()).unwrap();
    assert!(!done.has_errors(), "{:?}", done.diagnostics);
}

#[test]
fn a_root_file_of_another_kind_is_an_error() {
    use relate_gram::compose::{merge, Source};
    for root in [
        "{kind: \"property-graph\", files: 1, partition: \"sha256\"}\n",
        "{files: 1, partition: \"sha256\"}\n",
    ] {
        let source = Source {
            files: vec![file("d/p000.gram", "(a:A)\n")],
            root: Some(file("d/root.gram", root)),
        };
        let done = merge(&[source], &Default::default()).unwrap();
        assert!(done.has_errors(), "{root}");
        assert!(done.text.is_none());
    }
}

//! The `relate-gram` command.
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_relate-gram"))
}

fn reject_input(name: &str) -> String {
    format!(
        "{}/conformance/reject/{name}/input.txt",
        env!("CARGO_MANIFEST_DIR")
    )
}

fn fixture(path: &str) -> String {
    format!("{}/tests/fixtures/{path}", env!("CARGO_MANIFEST_DIR"))
}

fn run(args: &[&str]) -> Output {
    bin().args(args).output().unwrap()
}

fn text(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("relate-gram-cli-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

#[test]
fn help_and_version() {
    let o = run(&["--help"]);
    assert!(o.status.success());
    assert!(text(&o.stdout).contains("relate-gram check FILE..."));
    let o = run(&["--version"]);
    assert!(o.status.success());
    assert!(text(&o.stdout).starts_with("relate-gram "));
    assert_eq!(text(&o.stdout).lines().count(), 1);
}

#[test]
fn each_command_has_its_own_help() {
    let general = text(&run(&["--help"]).stdout);
    for command in [
        "check",
        "load",
        "export",
        "normalize",
        "fix",
        "identify",
        "sum",
        "merge",
        "part",
    ] {
        let o = run(&[command, "--help"]);
        assert!(o.status.success(), "{command}");
        let help = text(&o.stdout);
        assert!(
            help.contains(&format!("relate-gram {command} ")),
            "{command}"
        );
        assert_ne!(help, general, "{command}");
        assert_eq!(help, text(&run(&["help", command]).stdout), "{command}");
        // Every option named in a command's help is one the general help knows.
        for word in help.split_whitespace().filter(|w| w.starts_with("--")) {
            let flag = word.trim_matches(|c: char| !(c == '-' || c.is_ascii_alphabetic()));
            assert!(general.contains(flag), "{command}: {flag}");
        }
    }
}

#[test]
fn check_a_valid_file_succeeds() {
    let o = run(&["check", &fixture("valid/people.gram")]);
    assert!(o.status.success(), "{}", text(&o.stderr));
    assert!(text(&o.stdout).contains("checked 1 file(s): 0 error(s)"));
}

#[test]
fn check_an_invalid_file_shows_the_source_and_a_marker_and_fails() {
    let path = reject_input("rel-no-type");
    let o = run(&["check", &path]);
    assert_eq!(o.status.code(), Some(1));
    let err = text(&o.stderr);
    assert!(
        err.contains("error[rel.no-type]: a relationship needs a type"),
        "{err}"
    );
    assert!(err.contains(&format!("--> {path}:2:4")), "{err}");
    assert!(err.contains("2 | (a)-->(b)"), "{err}");
    assert!(err.contains("  |    ^^^"), "{err}");
    assert!(text(&o.stdout).contains("1 error(s)"));
}

#[test]
fn check_reads_standard_input() {
    let mut child = bin()
        .args(["check", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(b"(a)--(b)").unwrap();
    let o = child.wait_with_output().unwrap();
    assert_eq!(o.status.code(), Some(1));
    assert!(
        text(&o.stderr).contains("--> <stdin>:1:4"),
        "{}",
        text(&o.stderr)
    );
}

#[test]
fn check_several_files_counts_them_all() {
    let o = run(&[
        "check",
        &fixture("valid/people.gram"),
        &reject_input("rel-undirected"),
        &reject_input("key-empty"),
    ]);
    assert_eq!(o.status.code(), Some(1));
    assert!(
        text(&o.stdout).contains("checked 3 file(s): 2 error(s)"),
        "{}",
        text(&o.stdout)
    );
}

#[test]
fn warnings_are_shown_unless_quiet() {
    let path = fixture("valid/record-only.gram");
    let loud = run(&["check", &path]);
    assert!(text(&loud.stderr).contains("warning[file.record-not-stored]"));
    let quiet = run(&["check", "-q", &path]);
    assert!(!text(&quiet.stderr).contains("warning["));
    assert!(quiet.status.success());
}

#[test]
fn the_tags_option_turns_a_dropped_tag_into_an_error() {
    let path = fixture("valid/values.gram");
    assert!(run(&["check", &path]).status.success());
    let o = run(&["check", "--tags", "error", &path]);
    assert_eq!(o.status.code(), Some(1));
    assert!(text(&o.stderr).contains("error[value.tag]"));
}

#[test]
fn usage_mistakes_exit_with_two() {
    for args in [
        vec!["frobnicate"],
        vec!["check"],
        vec!["check", "--nope", "x.gram"],
        vec!["load", "x.gram"],
        vec!["export"],
        vec!["normalize"],
        vec!["check", "--tags", "maybe", "x.gram"],
        vec!["check", "--max-errors", "0", "x.gram"],
        vec!["check", "--db"],
    ] {
        let o = run(&args);
        assert_eq!(o.status.code(), Some(2), "{args:?}: {}", text(&o.stderr));
        assert!(text(&o.stderr).contains("relate-gram:"), "{args:?}");
    }
    let o = run(&["check", "/no/such/file.gram"]);
    assert_eq!(o.status.code(), Some(2));
    assert!(text(&o.stderr).contains("cannot read"));
}

#[test]
fn normalize_prints_canonical_gram() {
    let o = run(&["normalize", &fixture("reload/v1.gram")]);
    assert!(o.status.success(), "{}", text(&o.stderr));
    assert_eq!(
        text(&o.stdout),
        "(ada:Person {born: 1815, name: Ada, note: kept})\n\
         (grace:Person {name: Grace})\n\
         \n\
         (ada)-[k:KNOWS {since: 1840}]->(grace)\n"
    );
}

#[test]
fn normalize_rejects_an_invalid_file_and_writes_nothing() {
    let o = run(&["normalize", &reject_input("rel-no-type")]);
    assert_eq!(o.status.code(), Some(1));
    assert!(o.stdout.is_empty());
}

#[test]
fn normalize_can_write_to_a_file() {
    let dir = scratch("out");
    std::fs::create_dir_all(&dir).unwrap();
    let out = dir.join("out.gram");
    let o = run(&[
        "normalize",
        &fixture("reload/v1.gram"),
        "-o",
        out.to_str().unwrap(),
    ]);
    assert!(o.status.success());
    assert!(o.stdout.is_empty());
    assert!(std::fs::read_to_string(&out)
        .unwrap()
        .starts_with("(ada:Person"));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn load_then_export_through_a_database_on_disk() {
    let dir = scratch("db");
    let db = dir.to_str().unwrap();
    let o = run(&["load", &fixture("reload/v1.gram"), "--db", db]);
    assert!(o.status.success(), "{}", text(&o.stderr));
    assert!(
        text(&o.stdout).contains("2 node(s) and 1 relationship(s) created"),
        "{}",
        text(&o.stdout)
    );

    // a new process opens the database again and sees the graph
    let o = run(&["export", "--db", db]);
    assert!(o.status.success(), "{}", text(&o.stderr));
    assert_eq!(
        text(&o.stdout),
        "(ada:Person {born: 1815, name: Ada, note: kept})\n\
         (grace:Person {name: Grace})\n\
         \n\
         (ada)-[k:KNOWS {since: 1840}]->(grace)\n"
    );

    // loading the edited file matches the stored elements instead of duplicating them
    let o = run(&["load", &fixture("reload/v2.gram"), "--db", db]);
    assert!(o.status.success(), "{}", text(&o.stderr));
    assert!(
        text(&o.stdout).contains("1 node(s) and 1 relationship(s) created, 2 and 1 updated"),
        "{}",
        text(&o.stdout)
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_failed_load_says_the_database_is_unchanged() {
    let dir = scratch("fail");
    let db = dir.to_str().unwrap();
    let o = run(&["load", &reject_input("rel-no-type"), "--db", db]);
    assert_eq!(o.status.code(), Some(1));
    assert!(text(&o.stderr).contains("the database is unchanged"));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn export_options_choose_identifiers() {
    let dir = scratch("ids");
    let db = dir.to_str().unwrap();
    assert!(run(&["load", &fixture("reload/v1.gram"), "--db", db])
        .status
        .success());
    let o = run(&["export", "--db", db, "--identity", "generate"]);
    assert!(
        text(&o.stdout).starts_with("(n0:Person"),
        "{}",
        text(&o.stdout)
    );
    let o = run(&["export", "--db", db, "--identity", "property"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(text(&o.stderr).contains("export.config"));
    let _ = std::fs::remove_dir_all(&dir);
}

// --- fix ---------------------------------------------------------------

fn gram_in(dir: &std::path::Path, name: &str, text: &str) -> PathBuf {
    std::fs::create_dir_all(dir).unwrap();
    let p = dir.join(name);
    std::fs::write(&p, text).unwrap();
    p
}

const UNTYPED: &str = "// two people\n(a:N)-->(b:N)\n(a)-->(c:N)\n";

#[test]
fn fix_writes_a_new_file_and_leaves_the_original_alone() {
    let dir = scratch("fix-new");
    let input = gram_in(&dir, "people.gram", UNTYPED);
    let o = run(&["fix", input.to_str().unwrap(), "--rel-type", "KNOWS"]);
    assert!(o.status.success(), "{}", text(&o.stderr));
    let out = dir.join("people.fixed.gram");
    assert_eq!(
        std::fs::read_to_string(&out).unwrap(),
        "// two people\n(a:N)-[:KNOWS]->(b:N)\n(a)-[:KNOWS]->(c:N)\n"
    );
    assert_eq!(std::fs::read_to_string(&input).unwrap(), UNTYPED);
    let err = text(&o.stderr);
    assert!(err.contains("applied 2 fix(es)"), "{err}");
    assert!(err.contains("2 x rel.no-type"), "{err}");
    assert!(err.contains("people.fixed.gram"), "{err}");
    // the fixed file passes check
    assert!(run(&["check", out.to_str().unwrap()]).status.success());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn fix_never_replaces_an_existing_output() {
    let dir = scratch("fix-exists");
    let input = gram_in(&dir, "people.gram", UNTYPED);
    let existing = gram_in(&dir, "people.fixed.gram", "(keep)\n");
    let o = run(&["fix", input.to_str().unwrap(), "--rel-type", "KNOWS"]);
    assert_eq!(o.status.code(), Some(2));
    assert!(
        text(&o.stderr).contains("already exists"),
        "{}",
        text(&o.stderr)
    );
    assert_eq!(std::fs::read_to_string(&existing).unwrap(), "(keep)\n");
    // --force replaces it
    let o = run(&[
        "fix",
        input.to_str().unwrap(),
        "--rel-type",
        "KNOWS",
        "--force",
    ]);
    assert!(o.status.success(), "{}", text(&o.stderr));
    assert!(std::fs::read_to_string(&existing)
        .unwrap()
        .contains("KNOWS"));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn fix_names_the_output_for_a_file_that_does_not_end_in_gram() {
    let dir = scratch("fix-name");
    let input = gram_in(&dir, "people.txt", UNTYPED);
    let o = run(&["fix", input.to_str().unwrap(), "--rel-type", "K"]);
    assert!(o.status.success(), "{}", text(&o.stderr));
    assert!(dir.join("people.txt.fixed").exists());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn fix_can_write_to_a_named_file_or_standard_output() {
    let dir = scratch("fix-o");
    let input = gram_in(&dir, "people.gram", UNTYPED);
    let named = dir.join("named.gram");
    let o = run(&[
        "fix",
        input.to_str().unwrap(),
        "--rel-type",
        "K",
        "-o",
        named.to_str().unwrap(),
    ]);
    assert!(o.status.success());
    assert!(std::fs::read_to_string(&named).unwrap().contains("[:K]"));
    assert!(!dir.join("people.fixed.gram").exists());
    let o = run(&["fix", input.to_str().unwrap(), "--rel-type", "K", "-o", "-"]);
    assert!(o.status.success());
    assert!(text(&o.stdout).contains("(a:N)-[:K]->(b:N)"));
    assert!(!dir.join("people.fixed.gram").exists());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn fix_reads_standard_input_and_writes_standard_output() {
    let mut child = bin()
        .args(["fix", "-", "--rel-type", "K"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(b"(a:N)-->(b:N)\n")
        .unwrap();
    let o = child.wait_with_output().unwrap();
    assert!(o.status.success(), "{}", text(&o.stderr));
    assert_eq!(text(&o.stdout), "(a:N)-[:K]->(b:N)\n");
}

#[test]
fn fix_in_place_keeps_a_backup() {
    let dir = scratch("fix-inplace");
    let input = gram_in(&dir, "people.gram", UNTYPED);
    let o = run(&[
        "fix",
        input.to_str().unwrap(),
        "--rel-type",
        "K",
        "--in-place",
    ]);
    assert!(o.status.success(), "{}", text(&o.stderr));
    assert!(std::fs::read_to_string(&input).unwrap().contains("[:K]"));
    assert_eq!(
        std::fs::read_to_string(dir.join("people.gram.orig")).unwrap(),
        UNTYPED
    );
    assert!(!dir.join("people.fixed.gram").exists());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn fix_in_place_does_not_overwrite_a_backup_and_can_skip_it() {
    let dir = scratch("fix-backup");
    let input = gram_in(&dir, "people.gram", UNTYPED);
    gram_in(&dir, "people.gram.orig", "(older)\n");
    let o = run(&[
        "fix",
        input.to_str().unwrap(),
        "--rel-type",
        "K",
        "--in-place",
    ]);
    assert_eq!(o.status.code(), Some(2));
    assert_eq!(
        std::fs::read_to_string(&input).unwrap(),
        UNTYPED,
        "the input is untouched"
    );
    let o = run(&[
        "fix",
        input.to_str().unwrap(),
        "--rel-type",
        "K",
        "--in-place",
        "--no-backup",
    ]);
    assert!(o.status.success(), "{}", text(&o.stderr));
    assert_eq!(
        std::fs::read_to_string(dir.join("people.gram.orig")).unwrap(),
        "(older)\n"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn fix_with_nothing_to_fix_writes_nothing() {
    let dir = scratch("fix-none");
    let input = gram_in(&dir, "ok.gram", "(a:N)-[:T]->(b:N)\n");
    let o = run(&["fix", input.to_str().unwrap()]);
    assert!(o.status.success());
    assert!(
        text(&o.stderr).contains("nothing to fix"),
        "{}",
        text(&o.stderr)
    );
    assert!(!dir.join("ok.fixed.gram").exists());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn fix_without_the_needed_option_marks_the_errors_and_says_which_option_helps() {
    let dir = scratch("fix-hint");
    let input = gram_in(&dir, "people.gram", UNTYPED);
    let o = run(&["fix", input.to_str().unwrap()]);
    assert_eq!(o.status.code(), Some(1));
    let err = text(&o.stderr);
    assert!(err.contains("error[rel.no-type]"), "{err}");
    assert!(
        err.contains("hint: 2 error(s) of rel.no-type can be fixed with --rel-type NAME"),
        "{err}"
    );
    assert!(err.contains("marked 2 error(s)"), "{err}");
    // no fix applied, but the markers make the output differ from the input, so it is written
    let out = std::fs::read_to_string(dir.join("people.fixed.gram")).unwrap();
    assert_eq!(
        out.matches("// relate-gram: error[rel.no-type]").count(),
        2,
        "{out}"
    );
    assert_eq!(std::fs::read_to_string(&input).unwrap(), UNTYPED);

    // the next step: fix the original again with the option, replacing the output
    let o = run(&["fix", input.to_str().unwrap(), "--rel-type", "K", "--force"]);
    assert!(o.status.success(), "{}", text(&o.stderr));
    let out = std::fs::read_to_string(dir.join("people.fixed.gram")).unwrap();
    assert!(!out.contains("relate-gram:"), "{out}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn fix_no_annotate_writes_no_markers_and_nothing_when_nothing_changes() {
    let dir = scratch("fix-noannot");
    let input = gram_in(&dir, "people.gram", UNTYPED);
    let o = run(&["fix", input.to_str().unwrap(), "--no-annotate"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(
        text(&o.stderr).contains("nothing was written"),
        "{}",
        text(&o.stderr)
    );
    assert!(!dir.join("people.fixed.gram").exists());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn fix_no_annotate_removes_old_markers() {
    let dir = scratch("fix-strip");
    let input = gram_in(
        &dir,
        "old.gram",
        "// relate-gram: error[value.range]: old note\n(a:N)-[:T]->(b:N)\n",
    );
    let o = run(&["fix", input.to_str().unwrap(), "--no-annotate"]);
    assert!(o.status.success(), "{}", text(&o.stderr));
    assert_eq!(
        std::fs::read_to_string(dir.join("old.fixed.gram")).unwrap(),
        "(a:N)-[:T]->(b:N)\n"
    );
    assert!(
        text(&o.stderr).contains("removed 1 earlier annotation"),
        "{}",
        text(&o.stderr)
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn fix_annotates_the_errors_that_remain_in_the_output_file() {
    let dir = scratch("fix-annot-partial");
    let input = gram_in(&dir, "mixed.gram", "(a:N)-->(b:N)\n(c {r: 1..2})\n");
    let o = run(&["fix", input.to_str().unwrap(), "--rel-type", "K"]);
    assert_eq!(o.status.code(), Some(1));
    let out = std::fs::read_to_string(dir.join("mixed.fixed.gram")).unwrap();
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines[0], "(a:N)-[:K]->(b:N)");
    assert!(
        lines[1].starts_with("// relate-gram: error[value.range]"),
        "{out}"
    );
    assert_eq!(lines[2], "(c {r: 1..2})");
    assert!(
        text(&o.stderr).contains("mixed.fixed.gram:3:"),
        "{}",
        text(&o.stderr)
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn fix_usage_mistakes() {
    for args in [
        vec!["fix"],
        vec!["fix", "a.gram", "b.gram"],
        vec!["fix", "a.gram", "--direction", "up"],
        vec!["fix", "a.gram", "--octal", "hex"],
        vec!["fix", "a.gram", "--rel-type"],
        vec!["fix", "a.gram", "--in-place", "-o", "x.gram"],
        vec!["fix", "-", "--in-place"],
    ] {
        let o = run(&args);
        assert_eq!(o.status.code(), Some(2), "{args:?}: {}", text(&o.stderr));
    }
}

#[test]
fn fix_tags_error_removes_tags() {
    let dir = scratch("fix-tags");
    let input = gram_in(&dir, "t.gram", "(a {s: md`x`})\n");
    let o = run(&["fix", input.to_str().unwrap(), "--tags", "error"]);
    assert!(o.status.success(), "{}", text(&o.stderr));
    assert_eq!(
        std::fs::read_to_string(dir.join("t.fixed.gram")).unwrap(),
        "(a {s: `x`})\n"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

// --- the annotations extension (ADR-019, spec 013) ---------------------------------

const ANNOTATED: &str = "(a:N)\n(b:N)\n(a)-[r:R]->(b)\n[n:Doc {k: 1} | (a)]\n[c:Doc | r]\n";

fn annotated_file(name: &str) -> PathBuf {
    let dir = scratch(name);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("annotated.gram");
    std::fs::write(&path, ANNOTATED).unwrap();
    path
}

#[test]
fn annotations_are_refused_without_the_extension_and_the_error_names_it() {
    let path = annotated_file("ext-off");
    let o = run(&["check", path.to_str().unwrap()]);
    assert_eq!(o.status.code(), Some(1));
    assert!(text(&o.stderr).contains("--extension annotations"));
}

#[test]
fn check_and_normalize_take_the_extension() {
    let path = annotated_file("ext-on");
    let p = path.to_str().unwrap();
    let o = run(&["check", p, "--extension", "annotations"]);
    assert!(o.status.success(), "{}", text(&o.stderr));
    let o = run(&["normalize", p, "--extension", "annotations"]);
    assert!(o.status.success(), "{}", text(&o.stderr));
    let out = text(&o.stdout);
    assert!(out.contains("[n:Doc {k: 1} | (a)]"), "{out}");
    assert!(out.contains("[c:Doc | r]"), "{out}");
}

#[test]
fn load_and_export_take_the_extension_and_the_report_counts_annotations() {
    let path = annotated_file("ext-load");
    let db = path.parent().unwrap().join("db");
    let d = db.to_str().unwrap();
    let o = run(&[
        "load",
        path.to_str().unwrap(),
        "--db",
        d,
        "--extension",
        "annotations",
    ]);
    assert!(o.status.success(), "{}", text(&o.stderr));
    assert!(text(&o.stdout).contains("1 annotation(s) of nodes and 1 of relationships"));
    let o = run(&["export", "--db", d]);
    assert_eq!(
        o.status.code(),
        Some(1),
        "a relationship annotation needs the extension"
    );
    assert!(text(&o.stderr).contains("--extension annotations"));
    let o = run(&["export", "--db", d, "--extension", "annotations"]);
    assert!(o.status.success(), "{}", text(&o.stderr));
}

#[test]
fn an_unknown_extension_is_a_usage_error_and_fix_takes_none() {
    let path = annotated_file("ext-bad");
    let p = path.to_str().unwrap();
    let o = run(&["check", p, "--extension", "gramdoc"]);
    assert_eq!(o.status.code(), Some(2));
    let err = text(&o.stderr);
    assert!(
        err.contains("not a known extension") && err.contains("annotations"),
        "{err}"
    );
    let o = run(&["fix", p, "--extension", "annotations"]);
    assert_eq!(o.status.code(), Some(2));
}

#[test]
fn a_node_that_is_only_referenced_is_not_reported_by_check() {
    // Gram reads a bare `(a)` as declaring the node, so plain `check` accepts toy graphs quietly;
    // only the strict check of a stored graph (`check --join`) asks for more.
    let path = fixture("valid/identity.gram");
    let o = run(&["check", &path]);
    assert!(o.status.success());
    assert!(
        !text(&o.stderr).contains("id.reference-only"),
        "{}",
        text(&o.stderr)
    );
}

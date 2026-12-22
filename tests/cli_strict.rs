//! `relate-gram check --join` (ADR-020).
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_relate-gram"))
        .args(args)
        .output()
        .unwrap()
}

fn text(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
}

fn scratch(name: &str) -> PathBuf {
    let dir =
        std::env::temp_dir().join(format!("relate-gram-strict-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn put(dir: &Path, name: &str, body: &str) {
    let path = dir.join(name);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, body).unwrap();
}

fn s(p: &Path) -> &str {
    p.to_str().unwrap()
}

#[test]
fn a_directory_is_checked_as_one_graph() {
    let dir = scratch("dir");
    put(&dir, "a.gram", "(a:P)\n(b:P)");
    put(&dir, "sub/b.gram", "(a)-[:KNOWS]->(b)");
    let o = run(&["check", "--join", s(&dir)]);
    assert_eq!(o.status.code(), Some(0), "{}", text(&o.stderr));
    assert!(text(&o.stdout).contains("checked 2 file(s): 0 error(s), 0 warning(s)"));
}

#[test]
fn a_reference_to_nothing_fails_with_the_file_and_position() {
    let dir = scratch("undef");
    put(&dir, "a.gram", "(a:P)");
    put(&dir, "b.gram", "(a)-[:KNOWS]->(b)");
    let o = run(&["check", "--join", s(&dir)]);
    assert_eq!(o.status.code(), Some(1));
    let err = text(&o.stderr);
    assert!(err.contains("error[id.undefined-reference]"), "{err}");
    assert!(err.contains("b.gram:1:"), "{err}");
    assert!(text(&o.stdout).contains("1 error(s)"));
}

#[test]
fn without_join_each_file_is_checked_alone_as_before() {
    let dir = scratch("alone");
    put(&dir, "a.gram", "(a:P)");
    put(&dir, "b.gram", "(a)-[:KNOWS]->(b)");
    let o = run(&["check", s(&dir.join("a.gram")), s(&dir.join("b.gram"))]);
    assert_eq!(o.status.code(), Some(0));
    assert!(text(&o.stderr).contains("warning[id.reference-only]"));
}

#[test]
fn dot_entries_links_and_other_files_are_skipped() {
    let dir = scratch("skip");
    put(&dir, "a.gram", "(a:P)");
    put(&dir, ".git/bad.gram", "(x)-[:R]->(y)");
    put(&dir, ".hidden.gram", "(x)-[:R]->(y)");
    put(&dir, "notes.md", "(x)-[:R]->(y)");
    let outside = scratch("skip-outside");
    put(&outside, "other.gram", "(x)-[:R]->(y)");
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(outside.join("other.gram"), dir.join("link.gram")).unwrap();
        std::os::unix::fs::symlink(&outside, dir.join("linked")).unwrap();
    }
    let o = run(&["check", "--join", s(&dir)]);
    assert_eq!(o.status.code(), Some(0), "{}", text(&o.stderr));
    assert!(text(&o.stdout).contains("checked 1 file(s)"));
}

#[test]
fn a_directory_without_gram_files_is_a_usage_error() {
    let dir = scratch("empty");
    put(&dir, "notes.md", "text");
    let o = run(&["check", "--join", s(&dir)]);
    assert_eq!(o.status.code(), Some(2));
    assert!(text(&o.stderr).contains("no .gram file"));
}

#[test]
fn diagnostics_follow_the_byte_order_of_the_paths_and_repeat_exactly() {
    let dir = scratch("order");
    put(&dir, "b.gram", "(b1)-[:R]->(b2)");
    put(&dir, "a/z.gram", "(a1)-[:R]->(a2)");
    put(&dir, "a.gram", "(a0)-[:R]->(a3)");
    let first = run(&["check", "--join", s(&dir)]);
    let second = run(&["check", "--join", s(&dir)]);
    assert_eq!(first.stderr, second.stderr);
    let err = text(&first.stderr);
    let pos = |needle: &str| {
        err.find(needle)
            .unwrap_or_else(|| panic!("{needle} in {err}"))
    };
    // `a.gram` sorts before `a/z.gram` ('.' is 0x2E, '/' is 0x2F) and both before `b.gram`.
    assert!(pos("a.gram:") < pos("a/z.gram:"), "{err}");
    assert!(pos("a/z.gram:") < pos("b.gram:"), "{err}");
}

#[test]
fn standard_input_is_one_input() {
    let dir = scratch("stdin");
    put(&dir, "a.gram", "(a:P)");
    let mut child = Command::new(env!("CARGO_BIN_EXE_relate-gram"))
        .args(["check", "--join", s(&dir.join("a.gram")), "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(b"(a)-[:R]->(zzz)")
        .unwrap();
    let o = child.wait_with_output().unwrap();
    assert_eq!(o.status.code(), Some(1));
    assert!(
        text(&o.stderr).contains("<stdin>:1:"),
        "{}",
        text(&o.stderr)
    );
}

#[test]
fn require_ids_reports_elements_without_one() {
    let dir = scratch("ids");
    put(&dir, "a.gram", "(a:P)\n(:P {n: 1})");
    assert_eq!(run(&["check", "--join", s(&dir)]).status.code(), Some(0));
    let o = run(&["check", "--join", "--require-ids", s(&dir)]);
    assert_eq!(o.status.code(), Some(1));
    assert!(text(&o.stderr).contains("error[id.missing]"));
}

#[test]
fn max_errors_counts_across_inputs_and_says_it_stopped() {
    let dir = scratch("max");
    put(&dir, "a.gram", "(a)-[:R]->(b)\n(c)-[:R]->(d)");
    put(&dir, "b.gram", "(e)-[:R]->(f)\n(g)-[:R]->(h)");
    let o = run(&["check", "--join", "--max-errors", "3", s(&dir)]);
    assert_eq!(o.status.code(), Some(1));
    let err = text(&o.stderr);
    assert_eq!(
        err.matches("error[id.undefined-reference]").count(),
        3,
        "{err}"
    );
    assert!(err.contains("not shown"), "{err}");
    assert!(
        text(&o.stdout).contains("8 error(s)"),
        "{}",
        text(&o.stdout)
    );
}

#[test]
fn usage_mistakes_exit_with_two() {
    let dir = scratch("usage");
    put(&dir, "a.gram", "(a:P)");
    let f = s(&dir);
    for args in [
        vec!["load", "--require-ids", f, "--db", "x"],
        vec!["check", "--join", "--node-id-property", "email", f],
        vec!["check", "--join", "--relationship-id-property", "uid", f],
        vec!["check", "--join", "-", "-"],
        vec!["check", "--join"],
    ] {
        let o = run(&args);
        assert_eq!(o.status.code(), Some(2), "{args:?}: {}", text(&o.stderr));
    }
}

#[test]
fn join_checks_the_kind_in_a_file_name() {
    let dir = scratch("kind");
    put(&dir, "w1.rel.gram", "(a:P)");
    let o = run(&["check", "--join", s(&dir)]);
    assert_eq!(o.status.code(), Some(1));
    assert!(text(&o.stderr).contains("error[file.kind]"));
}

#[test]
fn quiet_hides_warnings_under_join() {
    let dir = scratch("quiet");
    put(&dir, "a.gram", "{kind: \"property-graph\", note: 1}\n(a:P)");
    let loud = run(&["check", "--join", s(&dir)]);
    assert!(
        text(&loud.stderr).contains("warning["),
        "{}",
        text(&loud.stderr)
    );
    let quiet = run(&["check", "--join", "-q", s(&dir)]);
    assert!(!text(&quiet.stderr).contains("warning["));
}

#[test]
fn require_ids_without_join_checks_each_file_alone() {
    let dir = scratch("require-ids-alone");
    put(&dir, "a.gram", "(a:P)\n(:Q)\n(a)-[:R]->(b:P)\n");
    put(&dir, "b.gram", "(c:P)\n");
    let (pa, pb) = (dir.join("a.gram"), dir.join("b.gram"));
    let (a, b) = (s(&pa), s(&pb));
    let plain = run(&["check", a]);
    assert_eq!(plain.status.code(), Some(0), "{}", text(&plain.stdout));
    let o = run(&["check", "--require-ids", a, b]);
    let out = text(&o.stdout);
    assert_eq!(o.status.code(), Some(1), "{out}");
    assert_eq!(text(&o.stderr).matches("id.missing").count(), 2, "{out}");
    assert!(out.contains("checked 2 file(s): 2 error(s)"), "{out}");
    // Each file alone: b has every identifier, and a reference in a is not judged across files.
    let ok = run(&["check", "--require-ids", b]);
    assert_eq!(ok.status.code(), Some(0), "{}", text(&ok.stdout));
}

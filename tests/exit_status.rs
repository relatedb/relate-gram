//! The one exit status rule of ADR-009 section 2.3: 0 success and yes, 1 the command ran and the
//! answer is no, 2 it could not do what was asked.

use std::path::{Path, PathBuf};
use std::process::Command;

fn workdir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("relate-gram-exit-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("good.gram"), "(a:P)\n(b:P)\n(a)-[:T]->(b)\n").unwrap();
    std::fs::write(dir.join("bad.gram"), "(a)-[]->(b)\n").unwrap();
    std::fs::create_dir_all(dir.join("baddir")).unwrap();
    std::fs::write(dir.join("baddir/bad.gram"), "(a)-[]->(b)\n").unwrap();
    dir
}

fn status(dir: &Path, args: &[&str]) -> i32 {
    let out = Command::new(env!("CARGO_BIN_EXE_relate-gram"))
        .current_dir(dir)
        .args(args)
        .output()
        .unwrap();
    out.status.code().unwrap()
}

#[test]
fn success_is_zero() {
    let d = workdir("ok");
    for args in [
        vec!["check", "good.gram"],
        vec!["load", "good.gram", "--db", "db"],
        vec!["export", "--db", "db"],
        vec!["normalize", "good.gram"],
        vec!["sum", "good.gram", "good.gram"],
        vec!["merge", "good.gram"],
        vec!["part", "good.gram", "-o", "parts"],
    ] {
        assert_eq!(status(&d, &args), 0, "{args:?}");
    }
}

#[test]
fn errors_found_or_left_are_one() {
    let d = workdir("no");
    for args in [
        vec!["check", "bad.gram"],
        vec!["check", "--join", "baddir"],
        vec!["check", "good.gram", "bad.gram"],
        vec!["fix", "bad.gram"],
    ] {
        assert_eq!(status(&d, &args), 1, "{args:?}");
    }
}

#[test]
fn a_refusal_is_two() {
    let d = workdir("refused");
    for args in [
        vec!["load", "bad.gram", "--db", "db"],
        vec!["load", "good.gram", "bad.gram", "--db", "db2"],
        vec!["load", "baddir", "--db", "db3"],
        vec!["normalize", "bad.gram"],
        vec!["sum", "good.gram", "bad.gram"],
        vec!["merge", "good.gram", "bad.gram"],
        vec!["part", "bad.gram", "-o", "parts"],
        vec!["identify", "bad.gram"],
    ] {
        assert_eq!(status(&d, &args), 2, "{args:?}");
    }
}

#[test]
fn a_database_that_cannot_be_written_as_gram_is_two() {
    let d = workdir("export");
    assert_eq!(status(&d, &["load", "good.gram", "--db", "db"]), 0);
    // The nodes have no `name`, so identity from that property cannot be given.
    let by_name = [
        "export",
        "--db",
        "db",
        "--identity",
        "property",
        "--node-id-property",
        "name",
    ];
    assert_eq!(status(&d, &by_name), 2);
    // A layout directory needs an identifier on every element, and these have none.
    assert_eq!(status(&d, &["load", "good.gram", "--db", "anon"]), 0);
    assert_eq!(status(&d, &["export", "--db", "anon", "--dir", "out"]), 2);
}

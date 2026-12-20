//! The merge-scenario script (scripts/merge-scenarios/run.sh): its table is stable and matches the
//! committed baseline (specs/014-strict-check). Skipped when `git` is not installed.
use std::process::Command;

fn git_available() -> bool {
    Command::new("git")
        .arg("--version")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

fn table() -> String {
    let root = env!("CARGO_MANIFEST_DIR");
    let out = Command::new(format!("{root}/scripts/merge-scenarios/run.sh"))
        .env("RELATE_GRAM", env!("CARGO_BIN_EXE_relate-gram"))
        .output()
        .expect("run the scenario script");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

#[test]
fn the_table_matches_the_baseline_and_is_stable() {
    if !git_available() {
        eprintln!("git not found; skipping");
        return;
    }
    let expected = std::fs::read_to_string(format!(
        "{}/scripts/merge-scenarios/expected.txt",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap();
    let first = table();
    assert_eq!(first, expected);
    assert_eq!(table(), first, "two runs differ");
    // RFC-009 section 2: gram as exported merges 3 of the 16 independent edit pairs.
    assert!(first.contains("merged without a conflict: 3 of 16"));
}

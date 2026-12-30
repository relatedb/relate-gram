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

#[test]
fn the_multiline_format_merges_more_pairs_and_still_catches_the_damage() {
    if !git_available() {
        eprintln!("git not found; skipping");
        return;
    }
    let root = env!("CARGO_MANIFEST_DIR");
    let out = Command::new(format!("{root}/scripts/merge-scenarios/run.sh"))
        .env("RELATE_GRAM", env!("CARGO_BIN_EXE_relate-gram"))
        .arg("multiline")
        .output()
        .expect("run the scenario script");
    assert!(out.status.success());
    let text = String::from_utf8(out.stdout).unwrap();
    let expected = std::fs::read_to_string(format!(
        "{root}/scripts/merge-scenarios/expected-multiline.txt"
    ))
    .unwrap();
    assert_eq!(text, expected);
    // Measured: 9 of 16 (specs/015-canonical-form, ADR-021 amended 2026-12-24), against 3 of 16 on today's export.
    assert!(text.contains("merged without a conflict: 9 of 16"));
    assert!(text.contains("undetected damage (WRONG or MISS): 0"));
}

#[test]
fn the_layout_directory_merges_more_pairs_and_still_catches_the_damage() {
    if !git_available() {
        eprintln!("git not found; skipping");
        return;
    }
    let root = env!("CARGO_MANIFEST_DIR");
    let out = Command::new(format!("{root}/scripts/merge-scenarios/run.sh"))
        .env("RELATE_GRAM", env!("CARGO_BIN_EXE_relate-gram"))
        .arg("layout")
        .output()
        .expect("run the scenario script");
    assert!(out.status.success());
    let text = String::from_utf8(out.stdout).unwrap();
    let expected = std::fs::read_to_string(format!(
        "{root}/scripts/merge-scenarios/expected-layout.txt"
    ))
    .unwrap();
    assert_eq!(text, expected);
    // Measured: 11 of 16 (specs/016-layout-directory), against 9 for the single multiline file.
    assert!(text.contains("merged without a conflict: 11 of 16"));
    assert!(text.contains("undetected damage (WRONG or MISS): 0"));
}

fn writers(count: &str, forms: &[&str]) -> String {
    writers_in(count, forms, false)
}

fn writers_in(count: &str, forms: &[&str], identify: bool) -> String {
    let root = env!("CARGO_MANIFEST_DIR");
    let mut cmd = Command::new(format!("{root}/scripts/merge-scenarios/writers.sh"));
    if identify {
        cmd.env("IDENTIFY", "1");
    }
    let out = cmd
        .env("RELATE_GRAM", env!("CARGO_BIN_EXE_relate-gram"))
        .env("WRITERS", count)
        .args(forms)
        .output()
        .expect("run the writers script");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

/// The result column of scenario `id` in a writers table.
fn result_of(table: &str, id: &str) -> String {
    table
        .lines()
        .find(|l| l.starts_with(id))
        .and_then(|l| l.split_whitespace().nth(2))
        .unwrap_or_else(|| panic!("no row for {id}"))
        .to_string()
}

/// Eight writers creating elements with minted identifiers: independent creations merge, a hub that
/// is the source of every new relationship conflicts, a copied prefix is a real conflict, and
/// today's sequential identifiers conflict (ADR-023). The 32-writer baseline is the ignored test.
#[test]
fn eight_writers_creating_elements_merge_as_the_scenarios_say() {
    if !git_available() {
        eprintln!("git not found; skipping");
        return;
    }
    let t = writers("8", &["one-file"]);
    for (id, want) in [
        ("W1", "ok"),
        ("W2", "FC"),
        ("W3", "ok"),
        ("W4", "dup*"),
        ("W5", "c"),
        ("W6", "FC"),
    ] {
        assert_eq!(result_of(&t, id), want, "{t}");
    }
}

/// The 32-writer table for both forms matches the committed baseline. About 90 seconds.
#[test]
#[ignore = "about 90 seconds; run with --ignored"]
fn thirty_two_writers_match_the_baseline() {
    if !git_available() {
        eprintln!("git not found; skipping");
        return;
    }
    let expected = std::fs::read_to_string(format!(
        "{}/scripts/merge-scenarios/expected-writers.txt",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap();
    assert_eq!(writers("32", &[]), expected);
}

/// The same table with every writer naming its elements through `identify` (spec 017, story 6):
/// the rows are those of the script's own minting. Eight writers, both forms.
#[test]
#[ignore = "about 30 seconds; run with --ignored"]
fn eight_writers_naming_through_identify_match_the_scenarios() {
    if !git_available() {
        eprintln!("git not found; skipping");
        return;
    }
    let t = writers_in("8", &[], true);
    for form in ["one-file", "partitioned"] {
        for (id, want) in [
            ("W1", "ok"),
            ("W2", "FC"),
            ("W3", "ok"),
            ("W4", "dup*"),
            ("W5", "c"),
            ("W6", "FC"),
        ] {
            let got = t
                .lines()
                .find(|l| l.starts_with(id) && l.contains(form))
                .and_then(|l| l.split_whitespace().nth(2))
                .unwrap_or_else(|| panic!("no row {id} {form}\n{t}"));
            assert_eq!(got, want, "{id} {form}\n{t}");
        }
    }
}

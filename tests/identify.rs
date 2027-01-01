//! The `identify` command (ADR-023 section 2.9, spec 017).
use relate::Database;
use relate_gram::settings::LoadSettings;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const PREFIX: &str = "w4k2m7qxa3c";

/// Run the command with a private writer configuration, so no test reads or writes the real one.
fn run_in(config: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_relate-gram"))
        .args(args)
        .env("XDG_CONFIG_HOME", config)
        .env("HOME", config)
        .env_remove("RELATE_GRAM_WRITER")
        .env_remove("RELATE_GRAM_COUNTER")
        .output()
        .unwrap()
}

fn run(args: &[&str]) -> Output {
    static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = N.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    run_in(&scratch(&format!("config-{n}")), args)
}

fn text(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "relate-gram-identify-{name}-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn s(p: &Path) -> &str {
    p.to_str().unwrap()
}

fn put(dir: &Path, name: &str, body: &str) -> PathBuf {
    let path = dir.join(name);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).unwrap();
    }
    std::fs::write(&path, body).unwrap();
    path
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap()
}

/// A graph in which every kind of element appears without an identifier, beside two with one.
const MIXED: &str = "\
(ada:Person {name: \"Ada\"})
(ada2:Person {name: \"Cy\"})
(:Person {name: \"Anon\"})
(ada)-[:KNOWS]->(:Person {name: \"Bo\"})
(ada)<-[:FOLLOWS]-(ada2)
";

/// The graph of a text, as a sorted list of lines with the identifiers taken out: labels, types,
/// properties and the shape of the connections (spec 017 FR-011).
fn shape(text: &str) -> Vec<String> {
    let db = Database::open(":memory:").unwrap();
    let mut conn = db.connect().unwrap();
    relate_gram::load(&mut conn, text.as_bytes(), &LoadSettings::default()).unwrap();
    shape_of(&mut conn)
}

/// The same for a database: the labels and properties of every node, and the type and properties
/// of every relationship with the names of its ends.
fn shape_of(conn: &mut relate::Connection) -> Vec<String> {
    let mut rows: Vec<String> = Vec::new();
    for r in conn
        .query("MATCH (n) RETURN labels(n) AS l, n.name AS name, n.k AS k")
        .unwrap()
        .rows
    {
        rows.push(format!("node {r:?}"));
    }
    for r in conn
        .query("MATCH (a)-[r]->(b) RETURN a.name AS a, type(r) AS t, r.w AS w, b.name AS b")
        .unwrap()
        .rows
    {
        rows.push(format!("rel {r:?}"));
    }
    rows.sort();
    rows
}

// ---- usage errors (T008) ------------------------------------------------------------------------

#[test]
fn usage_errors() {
    let dir = scratch("usage");
    let f = put(&dir, "g.gram", "(a)\n");
    for args in [
        vec!["identify", s(&f), "--start", "5"],
        vec!["identify", s(&f), "--some", "x"],
        vec!["identify", "--delegate", "--all"],
        vec!["identify", s(&f), "--delegate"],
        vec!["identify", s(&f), "--generate", "random"],
        vec!["identify", s(&f), "--prefix", "nonsense"],
        vec![
            "identify",
            s(&f),
            "--prefix",
            "w4k2m7qxa3c",
            "--mapping",
            "-",
            "-o",
            "-",
        ],
        // a mapping records the renames of --all
        vec![
            "identify",
            s(&f),
            "--prefix",
            "w4k2m7qxa3c",
            "--mapping",
            "m.tsv",
        ],
        // standard output cannot hold both the mapping and the JSON report
        vec![
            "identify",
            s(&f),
            "--all",
            "--prefix",
            "w4k2m7qxa3c",
            "--mapping",
            "-",
            "--json",
            "-o",
            s(&f.with_extension("out")),
        ],
    ] {
        let out = run(&args);
        assert_eq!(
            out.status.code(),
            Some(2),
            "{args:?}: {}",
            text(&out.stderr)
        );
    }
    assert_eq!(read(&f), "(a)\n", "a usage error changes nothing");
}

// ---- user story 1: name the anonymous elements --------------------------------------------------

fn identify_mixed(dir: &Path) -> (PathBuf, Output) {
    let f = put(dir, "g.gram", MIXED);
    let out = run(&["identify", s(&f), "--prefix", PREFIX, "--start", "1"]);
    (f, out)
}

#[test]
fn names_anonymous_nodes_and_relationships() {
    let dir = scratch("names");
    let (f, out) = identify_mixed(&dir);
    assert!(out.status.success(), "{}", text(&out.stderr));
    let got = read(&f);
    // The nodes first, in the canonical order of the input; then the relationships, with the
    // source of each as its start node has it after the run (stored direction).
    assert!(got.contains(&format!("({PREFIX}.1:Person")), "{got}");
    assert!(got.contains(&format!("({PREFIX}.2:Person")), "{got}");
    assert!(got.contains("`ada~w4k2m7qxa3c.3`:KNOWS"), "{got}");
    assert!(got.contains("`ada2~w4k2m7qxa3c.4`:FOLLOWS"), "{got}");
    assert!(
        !got.contains("(:Person"),
        "an anonymous node is left: {got}"
    );
    // Identifiers that were there are untouched, and nothing else about an element changes.
    assert!(got.contains("(ada:Person"), "{got}");
    assert!(got.contains("(ada2:Person"), "{got}");
    assert_eq!(shape(MIXED), shape(&got), "the graph changed");
    // The result meets the join rules and has an identifier on every element.
    let check = run(&["check", "--join", "--require-ids", s(&f)]);
    assert!(check.status.success(), "{}", text(&check.stderr));
}

#[test]
fn keeps_existing_identifiers_exactly_as_written() {
    let dir = scratch("keeps");
    // `n7` and `r7` are sequential, `x~y` has the wrong source, a quoted name has a space: none is
    // judged, all are kept.
    let input = "\
(n7:Thing)
(`team red`:Team)
(n7)-[r7:IN]->(`team red`)
(n7)-[`x~y`:AT]->(`team red`)
(:Thing {name: \"new\"})
";
    let f = put(&dir, "g.gram", input);
    let out = run(&["identify", s(&f), "--prefix", PREFIX, "--start", "1"]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    let got = read(&f);
    for kept in ["(n7:Thing", "(`team red`:Team", "[r7:IN]", "[`x~y`:AT]"] {
        assert!(got.contains(kept), "{kept} missing from\n{got}");
    }
    assert!(got.contains(&format!("({PREFIX}.1:Thing")), "{got}");
}

#[test]
fn a_graph_with_every_identifier_is_only_normalized() {
    let dir = scratch("named");
    let config = scratch("named-config");
    let input = "(a:Person {name: \"A\"})\n(b:Person)\n(a)-[`a~k1`:KNOWS]->(b)\n";
    let f = put(&dir, "g.gram", input);
    let out = run_in(&config, &["identify", s(&f)]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    let normalized = run(&["normalize", "--format", "multiline", s(&f)]);
    assert_eq!(read(&f), text(&normalized.stdout));
    assert!(
        !config.join("relate-gram").join("writer").exists(),
        "no prefix is drawn and no state is written when nothing is named"
    );
}

#[test]
fn same_input_prefix_and_start_give_the_same_bytes_and_a_second_run_changes_nothing() {
    let dir = scratch("same");
    let a = put(&dir, "a.gram", MIXED);
    let b = put(&dir, "b.gram", MIXED);
    for f in [&a, &b] {
        let out = run(&["identify", s(f), "--prefix", PREFIX, "--start", "7"]);
        assert!(out.status.success(), "{}", text(&out.stderr));
    }
    assert_eq!(read(&a), read(&b));
    let once = read(&a);
    let out = run(&["identify", s(&a), "--prefix", PREFIX, "--start", "99"]);
    assert!(out.status.success());
    assert_eq!(read(&a), once);
}

#[test]
fn a_path_has_each_element_defined_once() {
    let dir = scratch("path");
    let input = "(:A)-[:R]->(:B)-[:S]->(:C)\n";
    let f = put(&dir, "g.gram", input);
    let out = run(&["identify", s(&f), "--prefix", PREFIX, "--start", "1"]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    let got = read(&f);
    assert!(!got.contains("(:"), "{got}");
    for n in 1..=3 {
        assert_eq!(got.matches(&format!("{PREFIX}.{n}:")).count(), 1, "{got}");
    }
    let check = run(&["check", "--join", "--require-ids", s(&f)]);
    assert!(check.status.success(), "{}", text(&check.stderr));
    let shape_of = |t: &str| {
        let db = Database::open(":memory:").unwrap();
        let mut conn = db.connect().unwrap();
        relate_gram::load(&mut conn, t.as_bytes(), &LoadSettings::default()).unwrap();
        conn.query(
            "MATCH (a)-[r]->(b) RETURN labels(a) AS a, type(r) AS t, labels(b) AS b ORDER BY t",
        )
        .unwrap()
        .rows
        .into_iter()
        .map(|r| format!("{r:?}"))
        .collect::<Vec<_>>()
    };
    assert_eq!(shape_of(input), shape_of(&got));
}

#[test]
fn a_backward_arrow_is_named_from_its_stored_source() {
    let dir = scratch("backward");
    let f = put(&dir, "g.gram", "(a {})\n(b {})\n(a)<-[:R]-(b)\n");
    let out = run(&["identify", s(&f), "--prefix", PREFIX, "--start", "1"]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert!(
        read(&f).contains("(b)-[`b~w4k2m7qxa3c.1`:R]->(a)"),
        "{}",
        read(&f)
    );
}

#[test]
fn input_that_fails_the_join_rules_is_refused_and_not_changed() {
    let dir = scratch("gate");
    for (name, body) in [
        ("syntax.gram", "(a:Person\n"),
        ("twice.gram", "(a:Person {n: 1})\n(a:Person {n: 2})\n"),
        ("kind.gram", "(a)\n(x)-[a:R]->(y)\n"),
    ] {
        let f = put(&dir, name, body);
        let out = run(&["identify", s(&f), "--prefix", PREFIX]);
        assert_eq!(out.status.code(), Some(2), "{name}: {}", text(&out.stderr));
        assert_eq!(read(&f), body, "{name} must not change");
    }
}

#[test]
fn a_construct_the_canonical_form_does_not_cover_is_refused() {
    let dir = scratch("cover");
    let body = "[team | (a), (b)]\n(:Anon)\n";
    let f = put(&dir, "g.gram", body);
    let out = run(&["identify", s(&f), "--prefix", PREFIX]);
    assert_eq!(out.status.code(), Some(2), "{}", text(&out.stderr));
    assert_eq!(read(&f), body);
}

#[test]
fn output_option_and_standard_input() {
    let dir = scratch("output");
    let f = put(&dir, "g.gram", "(:Thing)\n");
    let o = dir.join("out.gram");
    let out = run(&[
        "identify",
        s(&f),
        "--prefix",
        PREFIX,
        "--start",
        "1",
        "-o",
        s(&o),
    ]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert_eq!(read(&f), "(:Thing)\n", "the input is unchanged with -o");
    assert!(read(&o).contains(&format!("({PREFIX}.1:Thing")));
    // standard input goes to standard output
    use std::io::Write;
    let mut child = Command::new(env!("CARGO_BIN_EXE_relate-gram"))
        .args(["identify", "-", "--prefix", PREFIX, "--start", "1"])
        .env("XDG_CONFIG_HOME", &dir)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(b"(:Thing)\n")
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert!(text(&out.stdout).contains(&format!("({PREFIX}.1:Thing")));
}

// ---- the report (FR-009) -----------------------------------------------------------------------

#[test]
fn the_report_goes_to_standard_error() {
    let dir = scratch("report");
    let f = put(&dir, "g.gram", MIXED);
    let out = run(&["identify", s(&f), "--prefix", PREFIX, "--start", "1"]);
    assert!(out.status.success());
    assert_eq!(
        text(&out.stdout),
        "",
        "nothing else goes to standard output"
    );
    let err = text(&out.stderr);
    assert!(err.contains("identify:"), "{err}");
    assert!(err.contains("4 named"), "{err}");
    assert!(err.contains("generator: prefix-counter"), "{err}");
    assert!(err.contains(&format!("prefix {PREFIX}")), "{err}");
    assert!(err.contains("counter 1..4"), "{err}");
    assert!(err.contains("changed:"), "{err}");
}

#[test]
fn the_report_as_json() {
    let dir = scratch("json");
    let f = put(&dir, "g.gram", MIXED);
    let o = dir.join("out.gram");
    let out = run(&[
        "identify",
        s(&f),
        "--prefix",
        PREFIX,
        "--start",
        "1",
        "-o",
        s(&o),
        "--json",
    ]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    let j = text(&out.stdout);
    for part in [
        "\"named\":4",
        "\"generator\":\"prefix-counter\"",
        &format!("\"prefix\":\"{PREFIX}\""),
        "\"from\":1",
        "\"to\":4",
    ] {
        assert!(j.contains(part), "{part} missing from {j}");
    }
    // a second output on standard output is refused
    let out = run(&["identify", "-", "--prefix", PREFIX, "--json"]);
    assert_eq!(out.status.code(), Some(2));
}

// ---- user story 3: the writer's own state --------------------------------------------------------

fn state_file(config: &Path) -> PathBuf {
    config.join("relate-gram").join("writer")
}

#[test]
fn the_first_run_draws_and_records_a_prefix_and_the_second_continues() {
    let dir = scratch("state-dir");
    let config = scratch("state-config");
    let f = put(&dir, "g.gram", "(:A)\n(:B)\n");
    let out = run_in(&config, &["identify", s(&f)]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    let st = read(&state_file(&config));
    let mut lines = st.lines();
    let prefix = lines.next().unwrap().to_string();
    assert!(prefix.starts_with('w') && prefix.len() >= 9, "{st}");
    assert_eq!(lines.next(), Some("3"), "two names were taken: {st}");
    assert!(text(&out.stderr).contains(&prefix), "{}", text(&out.stderr));
    let g = put(&dir, "h.gram", "(:C)\n");
    let out = run_in(&config, &["identify", s(&g)]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert!(read(&g).contains(&format!("{prefix}.3")), "{}", read(&g));
    assert!(!read(&f).contains("counter"), "no file holds writer state");
}

#[test]
fn a_prefix_flag_reads_and_changes_no_state() {
    let dir = scratch("flag-dir");
    let config = scratch("flag-config");
    let f = put(&dir, "g.gram", "(:A)\n");
    let out = run_in(
        &config,
        &["identify", s(&f), "--prefix", PREFIX, "--start", "5"],
    );
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert!(read(&f).contains(&format!("{PREFIX}.5")), "{}", read(&f));
    assert!(!state_file(&config).exists());
}

#[test]
fn delegate_prints_and_records_the_next_sub_prefix() {
    let config = scratch("delegate-config");
    let a = run_in(&config, &["identify", "--delegate"]);
    assert!(a.status.success(), "{}", text(&a.stderr));
    let b = run_in(&config, &["identify", "--delegate"]);
    let (a, b) = (text(&a.stdout), text(&b.stdout));
    assert!(a.trim().ends_with("_1"), "{a}");
    assert!(b.trim().ends_with("_2"), "{b}");
    assert_ne!(a, b);
    // With a named prefix and no state file, the file holds only the delegation.
    let config = scratch("delegate-config2");
    let out = run_in(&config, &["identify", "--delegate", "--prefix", PREFIX]);
    assert_eq!(text(&out.stdout).trim(), format!("{PREFIX}_1"));
    let st = read(&state_file(&config));
    assert!(st.starts_with("\n\n"), "{st:?}");
    assert!(st.contains(&format!("{PREFIX} 2")), "{st:?}");
}

#[test]
fn a_range_that_would_reissue_an_input_identifier_is_refused() {
    let dir = scratch("reissue");
    let f = put(&dir, "g.gram", &format!("(`{PREFIX}.1` {{}})\n(:A)\n"));
    let before = read(&f);
    let out = run(&["identify", s(&f), "--prefix", PREFIX, "--start", "1"]);
    assert_eq!(out.status.code(), Some(2), "{}", text(&out.stderr));
    assert!(
        text(&out.stderr).contains("identify.reissue"),
        "{}",
        text(&out.stderr)
    );
    assert!(text(&out.stderr).contains(&format!("{PREFIX}.1")));
    assert_eq!(read(&f), before);
}

#[test]
fn a_held_lock_fails_the_run() {
    let dir = scratch("lock-dir");
    let config = scratch("lock-config");
    std::fs::create_dir_all(config.join("relate-gram")).unwrap();
    std::fs::write(config.join("relate-gram").join("writer.lock"), "").unwrap();
    let f = put(&dir, "g.gram", "(:A)\n");
    let out = run_in(&config, &["identify", s(&f)]);
    assert_eq!(out.status.code(), Some(2), "{}", text(&out.stderr));
    assert!(text(&out.stderr).contains("lock"), "{}", text(&out.stderr));
    assert_eq!(read(&f), "(:A)\n");
}

#[test]
fn a_graph_with_nothing_to_name_draws_nothing() {
    let dir = scratch("nothing");
    let config = scratch("nothing-config");
    let f = put(&dir, "g.gram", "(a {})\n");
    let out = run_in(&config, &["identify", s(&f)]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert!(!state_file(&config).exists());
}

// ---- user story 4: a layout directory -------------------------------------------------------------

fn layout_root(dir: &Path, files: u32) {
    put(
        dir,
        "root.gram",
        &format!(
            "{{\n  kind: \"composite-property-graph\",\n  files: {files},\n  partition: \"sha256\",\n}}\n"
        ),
    );
}

#[test]
fn a_layout_directory_keeps_every_element_in_the_file_its_identifier_selects() {
    let dir = scratch("dir");
    layout_root(&dir, 4);
    let name0 = relate_gram::layout::file_name(0, 4);
    put(&dir, &name0, MIXED);
    put(&dir, "notes.txt", "keep me");
    let out = run(&["identify", s(&dir), "--prefix", PREFIX, "--start", "1"]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert_eq!(read(&dir.join("notes.txt")), "keep me");
    let mut all = String::new();
    for n in 0..4 {
        let name = relate_gram::layout::file_name(n, 4);
        let p = dir.join(&name);
        if p.exists() {
            all.push_str(&read(&p));
        }
    }
    assert_eq!(shape(&all), shape(MIXED));
    let check = run(&["check", s(&dir)]);
    assert!(check.status.success(), "{}", text(&check.stderr));
}

#[test]
fn a_directory_with_files_and_no_root_is_refused() {
    let dir = scratch("noroot");
    put(&dir, "a.gram", "(:A)\n");
    let out = run(&["identify", s(&dir)]);
    assert_eq!(out.status.code(), Some(2), "{}", text(&out.stderr));
    assert!(
        text(&out.stderr).contains("layout root"),
        "{}",
        text(&out.stderr)
    );
}

#[test]
fn an_output_file_with_a_directory_is_a_usage_error() {
    let dir = scratch("dir-o");
    layout_root(&dir, 4);
    let out = run(&["identify", s(&dir), "-o", s(&dir.join("x.gram"))]);
    assert_eq!(out.status.code(), Some(2), "{}", text(&out.stderr));
}

// ---- user story 2: identity from a property --------------------------------------------------------

#[test]
fn the_property_generator_uses_the_value_and_keeps_the_property() {
    let dir = scratch("prop");
    let f = put(&dir, "g.gram", "(:P {key: \"ann\"})\n(:P {key: \"bob\"})\n");
    let out = run(&[
        "identify",
        s(&f),
        "--generate",
        "property:key",
        "--prefix",
        PREFIX,
        "--start",
        "1",
    ]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    let got = read(&f);
    assert!(
        got.contains("(ann:P") && got.contains("key: \"ann\""),
        "{got}"
    );
    assert!(got.contains("(bob:P"), "{got}");
}

#[test]
fn the_property_generator_refuses_unusable_values_and_writes_nothing() {
    let dir = scratch("prop-bad");
    for (body, code) in [
        ("(:P {})\n", "identify.property-missing"),
        ("(:P {key: true})\n", "identify.property-unusable"),
        ("(:P {key: \"\"})\n", "identify.property-unusable"),
        ("(:P {key: \"a~b\"})\n", "identify.property-unusable"),
        (
            "(:P {key: \"x\"})\n(:P {key: \"x\"})\n",
            "identify.property-duplicate",
        ),
        ("(x {})\n(:P {key: \"x\"})\n", "identify.property-duplicate"),
    ] {
        let f = put(&dir, "g.gram", body);
        let out = run(&[
            "identify",
            s(&f),
            "--generate",
            "property:key",
            "--prefix",
            PREFIX,
            "--start",
            "1",
        ]);
        assert_eq!(out.status.code(), Some(2), "{body}: {}", text(&out.stderr));
        assert!(
            text(&out.stderr).contains(code),
            "{body}: {}",
            text(&out.stderr)
        );
        assert_eq!(read(&f), body);
    }
}

#[test]
fn a_relationship_under_the_property_generator_takes_a_minted_suffix() {
    let dir = scratch("prop-rel");
    let f = put(
        &dir,
        "g.gram",
        "(:P {key: \"ann\"})-[:R]->(:P {key: \"bob\"})\n",
    );
    let out = run(&[
        "identify",
        s(&f),
        "--generate",
        "property:key",
        "--prefix",
        PREFIX,
        "--start",
        "1",
    ]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert!(
        read(&f).contains(&format!("ann~{PREFIX}.1")),
        "{}",
        read(&f)
    );
}

// ---- user story 5: --all and the mapping ------------------------------------------------------------

#[test]
fn all_renames_every_element_and_the_mapping_records_the_old_ones() {
    let dir = scratch("all");
    let f = put(
        &dir,
        "g.gram",
        "(a:P {n: 1})\n(b:P {n: 2})\n(a)-[:R]->(b)\n",
    );
    let map = dir.join("map.txt");
    let out = run(&[
        "identify",
        s(&f),
        "--all",
        "--mapping",
        s(&map),
        "--prefix",
        PREFIX,
        "--start",
        "1",
    ]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    let got = read(&f);
    assert!(!got.contains("(a") && !got.contains("(b"), "{got}");
    assert!(
        got.contains(&format!("({PREFIX}.1:")) && got.contains(&format!("({PREFIX}.2:")),
        "{got}"
    );
    let m = read(&map);
    assert_eq!(m.lines().count(), 2, "{m}");
    assert!(m.starts_with("a\t") && m.contains("\nb\t"), "{m}");
    assert!(!text(&out.stderr).contains("not recorded"));
}

#[test]
fn all_without_a_mapping_says_the_old_identifiers_are_not_recorded() {
    let dir = scratch("all-note");
    let f = put(&dir, "g.gram", "(a:P)\n");
    let out = run(&[
        "identify",
        s(&f),
        "--all",
        "--prefix",
        PREFIX,
        "--start",
        "1",
    ]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert!(
        text(&out.stderr).contains("not recorded"),
        "{}",
        text(&out.stderr)
    );
    assert!(out.stdout.is_empty());
}

#[test]
fn the_mapping_cannot_share_standard_output_with_the_graph() {
    let dir = scratch("all-stdout");
    let f = put(&dir, "g.gram", "(a:P)\n");
    let out = run(&["identify", s(&f), "--all", "--mapping", "-", "-o", "-"]);
    assert_eq!(out.status.code(), Some(2), "{}", text(&out.stderr));
    let out = run(&[
        "identify",
        s(&f),
        "--all",
        "--mapping",
        "-",
        "--prefix",
        PREFIX,
        "--start",
        "1",
    ]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert_eq!(text(&out.stdout), format!("a\t{PREFIX}.1\n"));
}

#[test]
fn a_misplaced_element_moves_and_an_emptied_file_is_removed() {
    use relate_gram::layout;
    let dir = scratch("dir-move");
    layout_root(&dir, 4);
    // `a` selects some file; put it in a different one.
    let right = layout::partition_of_identifier(layout::partition_key("a"), 4);
    let wrong = (right + 1) % 4;
    let wrong_name = layout::file_name(wrong, 4);
    put(&dir, &wrong_name, "(a:P {n: 1})\n");
    let out = run(&["identify", s(&dir)]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert!(
        !dir.join(&wrong_name).exists(),
        "the emptied file is removed"
    );
    let right_name = layout::file_name(right, 4);
    assert!(
        read(&dir.join(&right_name)).contains("(a:P"),
        "{}",
        read(&dir.join(&right_name))
    );
    assert!(
        text(&out.stderr).contains(&right_name),
        "{}",
        text(&out.stderr)
    );
}

#[test]
fn an_unchanged_directory_keeps_its_files_byte_for_byte() {
    use relate_gram::layout;
    let dir = scratch("dir-same");
    layout_root(&dir, 4);
    let n = layout::partition_of_identifier(layout::partition_key("a"), 4);
    let name = layout::file_name(n, 4);
    let f = put(&dir, &name, "(a:P {n: 1})\n");
    let first = run(&["identify", s(&dir)]);
    assert!(first.status.success(), "{}", text(&first.stderr));
    let bytes = read(&f);
    let mtime = std::fs::metadata(&f).unwrap().modified().unwrap();
    let second = run(&["identify", s(&dir)]);
    assert!(second.status.success());
    assert_eq!(read(&f), bytes);
    assert_eq!(std::fs::metadata(&f).unwrap().modified().unwrap(), mtime);
}

// ---- user story 6: two writers, real git -------------------------------------------------------------

#[test]
fn two_writers_naming_into_one_layout_directory_merge_without_a_conflict() {
    if Command::new("git").arg("--version").output().is_err() {
        eprintln!("git not found; skipping");
        return;
    }
    let repo = scratch("git2");
    layout_root(&repo, 4);
    let git = |args: &[&str]| {
        let o = Command::new("git")
            .args(args)
            .current_dir(&repo)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_AUTHOR_NAME", "t")
            .env("GIT_AUTHOR_EMAIL", "t@example.invalid")
            .env("GIT_COMMITTER_NAME", "t")
            .env("GIT_COMMITTER_EMAIL", "t@example.invalid")
            .output()
            .unwrap();
        assert!(o.status.success(), "{args:?}: {}", text(&o.stderr));
    };
    git(&["init", "-q"]);
    git(&["symbolic-ref", "HEAD", "refs/heads/main"]);
    git(&["add", "-A"]);
    git(&["commit", "-q", "-m", "base"]);
    for (branch, prefix, word) in [("a", "wabcdefghij", "one"), ("b", "wklmnopqrst", "two")] {
        git(&["checkout", "-q", "-b", branch, "main"]);
        // Each writer types one anonymous element into the first partition file.
        let name = relate_gram::layout::file_name(0, 4);
        let f = repo.join(&name);
        std::fs::write(&f, format!("(:Memory {{text: \"{word}\"}})\n")).unwrap();
        let out = run_in(
            &scratch(&format!("git2-config-{branch}")),
            &["identify", s(&repo), "--prefix", prefix, "--start", "1"],
        );
        assert!(out.status.success(), "{}", text(&out.stderr));
        git(&["add", "-A"]);
        git(&["commit", "-q", "-m", branch]);
    }
    git(&["checkout", "-q", "a"]);
    git(&["merge", "-q", "--no-edit", "b"]);
    let check = run(&["check", s(&repo)]);
    assert!(check.status.success(), "{}", text(&check.stderr));
    let mut all = String::new();
    for n in 0..4 {
        let p = repo.join(relate_gram::layout::file_name(n, 4));
        if p.exists() {
            all.push_str(&read(&p));
        }
    }
    assert!(
        all.contains("wabcdefghij.1") && all.contains("wklmnopqrst.1"),
        "{all}"
    );
}

#[cfg(unix)]
#[test]
fn an_unwritable_directory_leaves_every_input_byte_identical() {
    use std::os::unix::fs::PermissionsExt;
    let dir = scratch("dir-ro");
    layout_root(&dir, 4);
    let name = relate_gram::layout::file_name(0, 4);
    let f = put(&dir, &name, MIXED);
    let before = read(&f);
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o555)).unwrap();
    let writable = std::fs::write(dir.join("probe"), "").is_ok();
    let out = run(&["identify", s(&dir), "--prefix", PREFIX, "--start", "1"]);
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o755)).unwrap();
    if writable {
        eprintln!("running with the right to write anywhere; skipping");
        return;
    }
    assert_eq!(out.status.code(), Some(2), "{}", text(&out.stderr));
    assert_eq!(read(&f), before);
}

// ---- the export round trip (spec 017 SC-001) ---------------------------------------------------------

#[test]
fn an_export_identified_with_all_passes_the_strict_check_and_loads_to_the_same_graph() {
    let dir = scratch("roundtrip");
    let mut src = String::new();
    for i in 0..300 {
        src.push_str(&format!("(n{i}:P {{name: \"p{i}\", k: {i}}})\n"));
    }
    for i in 0..300 {
        src.push_str(&format!(
            "(n{i})-[:KNOWS {{w: {i}}}]->(n{})\n",
            (i * 7 + 1) % 300
        ));
    }
    // From a database: its real export is what identify reads.
    let db = Database::open(":memory:").unwrap();
    let mut conn = db.connect().unwrap();
    relate_gram::load(&mut conn, src.as_bytes(), &LoadSettings::default()).unwrap();
    let before = shape_of(&mut conn);
    assert_eq!(before.len(), 600);
    let exported = relate_gram::export(&mut conn, &Default::default()).unwrap();
    let f = put(&dir, "g.gram", &exported);
    let out = run(&[
        "identify",
        s(&f),
        "--all",
        "--prefix",
        PREFIX,
        "--start",
        "1",
    ]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    let check = run(&["check", "--join", "--require-ids", s(&f)]);
    assert!(check.status.success(), "{}", text(&check.stderr));
    let identified = read(&f);
    assert!(identified.contains(PREFIX), "{identified}");
    // Loaded again, the labels, types, properties and connections are those of the database.
    let again = Database::open(":memory:").unwrap();
    let mut conn2 = again.connect().unwrap();
    relate_gram::load(&mut conn2, identified.as_bytes(), &LoadSettings::default()).unwrap();
    assert_eq!(shape_of(&mut conn2), before);
}

// ---- the review of PR 55 ------------------------------------------------------------------------------

#[test]
fn a_mapping_never_overwrites_the_graph_the_layout_or_the_writer_state() {
    let dir = scratch("mapping-collisions");
    layout_root(&dir, 4);
    let name0 = relate_gram::layout::file_name(0, 4);
    let part = put(&dir, &name0, "(a:P {})\n(a)-[:R]->(:P {})\n");
    let root = dir.join("root.gram");
    let root_before = read(&root);
    let part_before = read(&part);
    for target in [&root, &part] {
        let out = run(&[
            "identify",
            s(&dir),
            "--all",
            "--prefix",
            PREFIX,
            "--start",
            "1",
            "--mapping",
            s(target),
        ]);
        assert_eq!(out.status.code(), Some(2), "{}", text(&out.stderr));
        assert!(
            text(&out.stderr).contains("would overwrite"),
            "{}",
            text(&out.stderr)
        );
    }
    assert_eq!(read(&root), root_before);
    assert_eq!(read(&part), part_before);

    let f = put(&dir, "g.gram", "(a:P {})\n");
    for args in [
        vec!["--mapping", s(&f)],
        vec!["--mapping", s(&f), "-o", s(&f)],
    ] {
        let mut full = vec!["identify", s(&f), "--all", "--prefix", PREFIX];
        full.extend(args.iter());
        let out = run(&full);
        assert_eq!(
            out.status.code(),
            Some(2),
            "{full:?}: {}",
            text(&out.stderr)
        );
    }
    assert_eq!(read(&f), "(a:P {})\n");

    // the writer's state file
    let config = scratch("mapping-state-config");
    let state = config.join("relate-gram").join("writer");
    std::fs::create_dir_all(state.parent().unwrap()).unwrap();
    std::fs::write(&state, format!("{PREFIX}\n5\n")).unwrap();
    let out = run_in(
        &config,
        &["identify", s(&f), "--all", "--mapping", s(&state)],
    );
    assert_eq!(out.status.code(), Some(2), "{}", text(&out.stderr));
    assert_eq!(read(&state), format!("{PREFIX}\n5\n"));
}

#[test]
fn a_mapping_escapes_tabs_and_newlines_in_identifiers() {
    let dir = scratch("mapping-escape");
    let f = put(&dir, "g.gram", "(`a\\tb`:P {})\n");
    let m = dir.join("m.tsv");
    let out = run(&[
        "identify",
        s(&f),
        "--all",
        "--prefix",
        PREFIX,
        "--start",
        "1",
        "--mapping",
        s(&m),
    ]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    let mapping = read(&m);
    let line = mapping.lines().next().unwrap();
    assert_eq!(line.matches('\t').count(), 1, "{mapping:?}");
}

#[test]
fn all_says_the_old_identifiers_are_not_recorded_in_json_mode_too() {
    let dir = scratch("json-note");
    let f = put(&dir, "g.gram", "(a:P {})\n");
    let out = run(&["identify", s(&f), "--all", "--prefix", PREFIX, "--json"]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert!(
        text(&out.stderr).contains("not recorded"),
        "{}",
        text(&out.stderr)
    );
    let json = text(&out.stdout);
    assert!(
        json.trim_start().starts_with('{') && json.trim().lines().count() == 1,
        "{json}"
    );
}

#[test]
fn the_json_report_names_the_file_written() {
    let dir = scratch("json-files");
    let f = put(&dir, "g.gram", "(:P {})\n");
    let to = dir.join("named.gram");
    let out = run(&[
        "identify",
        s(&f),
        "-o",
        s(&to),
        "--prefix",
        PREFIX,
        "--start",
        "1",
        "--json",
    ]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    let json = text(&out.stdout);
    assert!(
        json.contains(&format!("\"files\":[\"{}\"]", s(&to))),
        "{json}"
    );
    assert_eq!(read(&f), "(:P {})\n", "the input is untouched");
}

#[test]
fn all_keeps_a_reference_a_reference() {
    let dir = scratch("keep-reference");
    // `(a)` on its own line only refers to the node defined above it.
    let f = put(
        &dir,
        "g.gram",
        "(a:P {name: \"A\"})\n(a)\n(a)-[:R]->(b:P {name: \"B\"})\n",
    );
    let out = run(&[
        "identify",
        s(&f),
        "--all",
        "--prefix",
        PREFIX,
        "--start",
        "1",
    ]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    let check = run(&["check", "--join", "--require-ids", s(&f)]);
    assert!(
        check.status.success(),
        "{}{}",
        read(&f),
        text(&check.stderr)
    );
}

#[test]
fn a_property_key_equal_to_another_elements_identifier_is_refused_with_all() {
    let dir = scratch("key-collides");
    // a has key b, and b has key c: a would take the identifier b, which another node has now
    let src = "(a:P {key: \"b\"})\n(b:P {key: \"c\"})\n";
    let f = put(&dir, "g.gram", src);
    let out = run(&["identify", s(&f), "--all", "--generate", "property:key"]);
    assert_eq!(out.status.code(), Some(2), "{}", text(&out.stderr));
    assert!(
        text(&out.stderr).contains("identify.property-duplicate"),
        "{}",
        text(&out.stderr)
    );
    assert_eq!(read(&f), src);
}

#[test]
fn a_counter_at_the_end_of_its_range_is_refused() {
    let dir = scratch("overflow");
    let f = put(&dir, "g.gram", "(:P {})\n(:P {})\n");
    let max = u64::MAX.to_string();
    let out = run(&["identify", s(&f), "--prefix", PREFIX, "--start", &max]);
    assert_eq!(out.status.code(), Some(2), "{}", text(&out.stderr));
    assert!(
        text(&out.stderr).contains("counter"),
        "{}",
        text(&out.stderr)
    );
    assert_eq!(read(&f), "(:P {})\n(:P {})\n");
}

#[test]
fn a_delegation_counter_at_the_end_of_its_range_is_refused() {
    let config = scratch("delegate-overflow");
    let state = config.join("relate-gram").join("writer");
    std::fs::create_dir_all(state.parent().unwrap()).unwrap();
    let text_in = format!("{PREFIX}\n1\n{PREFIX} {}\n", u64::MAX);
    std::fs::write(&state, &text_in).unwrap();
    let out = run_in(&config, &["identify", "--delegate"]);
    assert_eq!(out.status.code(), Some(2), "{}", text(&out.stderr));
    assert_eq!(read(&state), text_in, "the state file is not changed");
}

#[cfg(unix)]
#[test]
fn a_rewritten_partition_keeps_its_permissions() {
    use std::os::unix::fs::PermissionsExt;
    let dir = scratch("dir-perms");
    layout_root(&dir, 4);
    let name0 = relate_gram::layout::file_name(0, 4);
    let f = put(&dir, &name0, "(:P {})\n");
    std::fs::set_permissions(&f, std::fs::Permissions::from_mode(0o600)).unwrap();
    let out = run(&["identify", s(&dir), "--prefix", PREFIX, "--start", "1"]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    let mode = |p: &Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o777;
    if f.exists() {
        assert_eq!(mode(&f), 0o600);
    }
    for e in std::fs::read_dir(&dir).unwrap() {
        let p = e.unwrap().path();
        if p.extension().is_some_and(|x| x == "gram") && p.file_name().unwrap() != "root.gram" {
            assert!(mode(&p) & 0o077 == 0 || p != f, "{p:?}");
        }
    }
}

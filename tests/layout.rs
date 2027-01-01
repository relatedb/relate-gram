//! The layout directory, `export --dir` and the storage rules (ADR-022, ADR-023, spec 016).
use relate::Database;
use relate_gram::layout::{self, file_name, partition_of};
use relate_gram::settings::{ExportSettings, IdentityMode, LoadSettings};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const GRAPH: &str = "\
(ada:Person {name: \"Ada\"})
(bob:Person {name: \"Bob\"})
(cy:Person {name: \"Cy\"})
(ada)-[`ada~k1`:KNOWS {since: 2020}]->(bob)
(ada)-[`ada~k2`:KNOWS]->(cy)
(bob)-[`bob~k1`:KNOWS]->(cy)
";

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
        std::env::temp_dir().join(format!("relate-gram-layout-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn s(p: &Path) -> &str {
    p.to_str().unwrap()
}

fn put(dir: &Path, name: &str, body: &str) {
    let path = dir.join(name);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, body).unwrap();
}

fn db_with(src: &str) -> relate::Connection {
    let db = Database::open(":memory:").unwrap();
    let mut conn = db.connect().unwrap();
    relate_gram::load(&mut conn, src.as_bytes(), &LoadSettings::default()).expect("load");
    std::mem::forget(db);
    conn
}

fn export_layout(src: &str, files: u32) -> relate_gram::LayoutExport {
    let mut conn = db_with(src);
    relate_gram::export_layout(&mut conn, &ExportSettings::default(), files).expect("export")
}

/// Write `GRAPH` as a layout directory of `files` partitions, through the command.
fn layout_dir(name: &str, src: &str, files: u32) -> PathBuf {
    let dir = scratch(name);
    let out = export_layout(src, files);
    for (n, t) in &out.files {
        put(&dir, n, t);
    }
    put(&dir, "root.gram", &out.root);
    dir
}

fn names(dir: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    v.sort();
    v
}

#[test]
fn the_root_file_is_the_record_in_the_canonical_form() {
    let out = export_layout(GRAPH, 256);
    assert_eq!(
        out.root,
        "{\n  kind: \"composite-property-graph\",\n  files: 256,\n  partition: \"sha256\",\n}\n"
    );
}

#[test]
fn every_element_is_in_the_file_its_partition_key_selects() {
    for files in [1u32, 4, 256, 4096] {
        let out = export_layout(GRAPH, files);
        let mut seen = 0;
        for (name, body) in &out.files {
            let n = layout::parse_file_name(name, files).expect("a partition file name");
            for line in body.lines().filter(|l| l.starts_with('(')) {
                let id = line[1..].split([')', ':', ' ']).next().unwrap();
                assert_eq!(partition_of(id, files), n, "{id} at {files}");
                seen += 1;
            }
        }
        // Three nodes, and the three relationships are written as `(start)-[...` with the start node.
        assert_eq!(seen, 6, "files {files}");
    }
}

#[test]
fn a_relationship_is_in_the_file_of_its_start_node() {
    let out = export_layout(GRAPH, 4096);
    let file_of = |what: &str| {
        out.files
            .iter()
            .find(|(_, t)| t.contains(what))
            .map(|(n, _)| n.clone())
            .unwrap()
    };
    assert_eq!(file_of("`ada~k1`"), file_of("(ada:Person"));
    assert_eq!(file_of("`ada~k2`"), file_of("(ada:Person"));
    assert_eq!(file_of("`bob~k1`"), file_of("(bob:Person"));
}

#[test]
fn partition_vectors_agree_with_the_published_digests() {
    // The first two bytes of sha256("ada") are 0xfdee, of sha256("bob") 0x..., checked with
    // `shasum -a 256`.
    assert_eq!(partition_of("ada", 1), 0);
    assert_eq!(partition_of("ada", 2), 1);
    assert_eq!(partition_of("ada", 4), 3);
    assert_eq!(partition_of("ada", 256), 0xfd);
    assert_eq!(partition_of("ada", 4096), 0xfde);
    assert_eq!(file_name(0xfde, 4096), "pfde.gram");
}

#[test]
fn a_directory_loads_and_exports_to_the_same_bytes() {
    let dir = layout_dir("roundtrip", GRAPH, 4);
    let db = scratch("roundtrip-db");
    let o = run(&["load", s(&dir), "--db", s(&db.join("g"))]);
    assert_eq!(o.status.code(), Some(0), "{}", text(&o.stderr));
    assert!(text(&o.stdout).contains("3 node(s) and 3 relationship(s) created"));
    let again = scratch("roundtrip-out");
    let o = run(&["export", "--db", s(&db.join("g")), "--dir", s(&again)]);
    assert_eq!(o.status.code(), Some(0), "{}", text(&o.stderr));
    // The count of an existing layout is kept, so a layout written again with the same count is
    // the same bytes; here the new directory takes the default count, so compare with it.
    let default = export_layout(GRAPH, 4096);
    assert_eq!(
        std::fs::read_to_string(again.join("root.gram")).unwrap(),
        default.root
    );
    for (n, t) in &default.files {
        assert_eq!(&std::fs::read_to_string(again.join(n)).unwrap(), t);
    }
    let o = run(&[
        "export",
        "--db",
        s(&db.join("g")),
        "--dir",
        s(&again),
        "--files",
        "4",
    ]);
    assert_eq!(o.status.code(), Some(0), "{}", text(&o.stderr));
    for (n, t) in &export_layout(GRAPH, 4).files {
        assert_eq!(&std::fs::read_to_string(again.join(n)).unwrap(), t);
    }
}

#[test]
fn export_writes_the_gitignore_once_and_leaves_other_files_alone() {
    let db = scratch("gi-db");
    let dbp = db.join("g");
    let g = scratch("gi-src");
    put(&g, "g.gram", GRAPH);
    assert_eq!(
        run(&["load", s(&g.join("g.gram")), "--db", s(&dbp)])
            .status
            .code(),
        Some(0)
    );
    let dir = scratch("gi");
    let o = run(&["export", "--db", s(&dbp), "--dir", s(&dir), "--files", "2"]);
    assert_eq!(o.status.code(), Some(0), "{}", text(&o.stderr));
    assert_eq!(
        std::fs::read_to_string(dir.join(".gitignore")).unwrap(),
        ".relate/\n.relate.lock\n.relate.writer\n"
    );
    put(&dir, ".gitignore", "mine\n");
    put(&dir, "notes.txt", "keep");
    let o = run(&["export", "--db", s(&dbp), "--dir", s(&dir)]);
    assert_eq!(o.status.code(), Some(0), "{}", text(&o.stderr));
    assert_eq!(
        std::fs::read_to_string(dir.join(".gitignore")).unwrap(),
        "mine\n"
    );
    assert_eq!(
        std::fs::read_to_string(dir.join("notes.txt")).unwrap(),
        "keep"
    );
}

#[test]
fn a_change_of_count_rewrites_the_whole_layout() {
    let g = scratch("count-src");
    put(&g, "g.gram", GRAPH);
    let dbp = scratch("count-db").join("g");
    assert_eq!(
        run(&["load", s(&g.join("g.gram")), "--db", s(&dbp)])
            .status
            .code(),
        Some(0)
    );
    let dir = scratch("count");
    run(&[
        "export",
        "--db",
        s(&dbp),
        "--dir",
        s(&dir),
        "--files",
        "256",
    ]);
    let before = names(&dir);
    assert!(
        before.iter().any(|n| n.len() == 8 && n.starts_with('p')),
        "{before:?}"
    );
    let o = run(&["export", "--db", s(&dbp), "--dir", s(&dir), "--files", "2"]);
    assert_eq!(o.status.code(), Some(0), "{}", text(&o.stderr));
    assert!(text(&o.stdout).contains("removed"), "{}", text(&o.stdout));
    for n in names(&dir) {
        assert!(
            n == "root.gram" || n == ".gitignore" || layout::parse_file_name(&n, 2).is_some(),
            "{n}"
        );
    }
    let o = run(&["check", s(&dir)]);
    assert_eq!(o.status.code(), Some(0), "{}", text(&o.stderr));
}

#[test]
fn export_refuses_a_directory_that_is_not_a_layout() {
    let g = scratch("refuse-src");
    put(&g, "g.gram", GRAPH);
    let dbp = scratch("refuse-db").join("g");
    run(&["load", s(&g.join("g.gram")), "--db", s(&dbp)]);
    let dir = scratch("refuse");
    put(&dir, "thesis.tex", "x");
    let o = run(&["export", "--db", s(&dbp), "--dir", s(&dir)]);
    assert_eq!(o.status.code(), Some(2));
    assert!(
        text(&o.stderr).contains("no layout root"),
        "{}",
        text(&o.stderr)
    );
    assert_eq!(names(&dir), vec!["thesis.tex"]);
    // A directory with only dot entries is empty enough.
    let empty = scratch("refuse-dots");
    put(&empty, ".git/HEAD", "ref");
    let o = run(&[
        "export",
        "--db",
        s(&dbp),
        "--dir",
        s(&empty),
        "--files",
        "1",
    ]);
    assert_eq!(o.status.code(), Some(0), "{}", text(&o.stderr));
}

#[test]
fn export_of_unidentified_elements_names_the_ways_forward() {
    let mut conn = db_with("(:P)\n(a:P)\n(a)-[:T]->(a)");
    let f = relate_gram::export_layout(&mut conn, &ExportSettings::default(), 4).unwrap_err();
    let all = f
        .diagnostics
        .iter()
        .map(|d| d.message.clone())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        all.contains("--identity property --node-id-property NAME"),
        "{all}"
    );
    assert!(all.contains("relate-gram identify"), "{all}");
}

#[test]
fn export_lists_the_elements_a_layout_cannot_hold() {
    let mut conn = db_with("(a:P)\n(b:P)\n(a)-[:T]->(b)");
    // A node with no identifier and a relationship with none.
    let f = relate_gram::export_layout(&mut conn, &ExportSettings::default(), 4).unwrap_err();
    let all: Vec<&str> = f.diagnostics.iter().map(|d| d.message.as_str()).collect();
    assert!(
        all.iter()
            .any(|m| m.contains("relationship") && m.contains("no identifier")),
        "{all:?}"
    );
    let mut conn = db_with("(a:P)\n(`b~x`:P)\n(a)-[`wrong`:T]->(`b~x`)\n(a)-[`b~y`:T]->(`b~x`)");
    let f = relate_gram::export_layout(&mut conn, &ExportSettings::default(), 4).unwrap_err();
    let all = f
        .diagnostics
        .iter()
        .map(|d| d.message.clone())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(all.contains("contains `~`"), "{all}");
    assert!(all.contains("`wrong`"), "{all}");
    assert!(
        all.contains("`b~y` starts with `b`, but its start node is `a`"),
        "{all}"
    );
    // Nothing is written by the command.
    let g = scratch("hold-src");
    put(&g, "g.gram", "(a:P)\n(b:P)\n(a)-[:T]->(b)");
    let dbp = scratch("hold-db").join("g");
    run(&["load", s(&g.join("g.gram")), "--db", s(&dbp)]);
    let dir = scratch("hold").join("out");
    let o = run(&["export", "--db", s(&dbp), "--dir", s(&dir)]);
    assert_eq!(o.status.code(), Some(2));
    assert!(!dir.exists());
}

#[test]
fn identity_from_a_property_becomes_the_identifier() {
    let mut conn = db_with("({k: \"n1\", name: \"Ada\"})\n({k: \"n2\"})");
    let settings = ExportSettings {
        identity: IdentityMode::Property,
        node_id_property: Some("k".into()),
        ..ExportSettings::default()
    };
    let out = relate_gram::export_layout(&mut conn, &settings, 1).unwrap();
    let t = &out.files[0].1;
    assert!(t.contains("(n1 {"), "{t}");
    assert!(t.contains("k: \"n1\""), "{t}");
}

#[test]
fn check_reads_a_layout_directory_as_one_graph() {
    let dir = layout_dir("check-ok", GRAPH, 4);
    let o = run(&["check", s(&dir)]);
    assert_eq!(o.status.code(), Some(0), "{}", text(&o.stderr));
    assert!(
        text(&o.stdout).contains("checked 4 file(s): 0 error(s), 0 warning(s)"),
        "{}",
        text(&o.stdout)
    );
    let o = run(&["check", "--join", s(&dir)]);
    assert_eq!(o.status.code(), Some(0));
    let o = run(&["check", "--format", "multiline", s(&dir)]);
    assert_eq!(o.status.code(), Some(0), "{}", text(&o.stderr));
}

#[test]
fn the_root_file_alone_names_the_directory_form() {
    let dir = layout_dir("root-alone", GRAPH, 4);
    for cmd in ["check", "load"] {
        let root = dir.join("root.gram");
        let mut args = vec![cmd, s(&root)];
        let db = scratch("root-alone-db").join("g");
        if cmd == "load" {
            args.extend(["--db", s(&db)]);
        }
        let o = run(&args);
        let status = if cmd == "check" { 1 } else { 2 };
        assert_eq!(o.status.code(), Some(status), "{cmd}");
        assert!(
            text(&o.stderr)
                .contains("this file describes a directory of partition files; pass the directory"),
            "{}",
            text(&o.stderr)
        );
    }
}

#[test]
fn layout_root_problems() {
    for (body, what) in [
        ("{\n  kind: \"composite-property-graph\",\n  partition: \"sha256\",\n}\n", "no `files`"),
        ("{\n  kind: \"composite-property-graph\",\n  files: 100,\n  partition: \"sha256\",\n}\n", "power of two"),
        ("{\n  kind: \"composite-property-graph\",\n  files: 4,\n  partition: \"md5\",\n}\n", "`md5`"),
        ("{\n  kind: \"composite-property-graph\",\n  files: 4,\n}\n", "no `partition`"),
        (
            "{\n  kind: \"composite-property-graph\",\n  files: 4,\n  partition: \"sha256\",\n}\n\n(a {})\n",
            "record only",
        ),
    ] {
        let dir = layout_dir("root-bad", GRAPH, 4);
        put(&dir, "root.gram", body);
        let o = run(&["check", s(&dir)]);
        assert_eq!(o.status.code(), Some(1), "{what}");
        let err = text(&o.stderr);
        assert!(err.contains("error[layout.root]") && err.contains(what), "{what}: {err}");
    }
}

#[test]
fn another_record_property_in_the_root_is_reported_as_not_stored() {
    let dir = layout_dir("root-name", GRAPH, 4);
    put(
        &dir,
        "root.gram",
        "{\n  kind: \"composite-property-graph\",\n  files: 4,\n  name: \"people\",\n  partition: \"sha256\",\n}\n",
    );
    let o = run(&["check", s(&dir)]);
    assert_eq!(o.status.code(), Some(0));
    let err = text(&o.stderr);
    assert!(
        err.contains("warning[file.record-not-stored]") && err.contains("name"),
        "{err}"
    );
    assert!(
        !err.contains("files") || !err.contains("not stored: files"),
        "{err}"
    );
}

#[test]
fn file_names_are_checked() {
    let dir = layout_dir("names", GRAPH, 4);
    put(&dir, "w1.rel.gram", "(x {})");
    put(&dir, "sub/p0.gram", "(y {})");
    put(&dir, "p9.gram", "(z {})");
    let o = run(&["check", s(&dir)]);
    assert_eq!(o.status.code(), Some(1));
    let err = text(&o.stderr);
    for f in ["w1.rel.gram", "sub/p0.gram", "p9.gram"] {
        assert!(
            err.lines()
                .any(|l| l.starts_with("error[layout.file-name]")),
            "{err}"
        );
        assert!(
            err.contains(&format!("{f}` is not the name of a partition file")),
            "{f}: {err}"
        );
    }
}

#[test]
fn a_misplaced_element_is_reported_with_both_files() {
    let dir = layout_dir("misplaced", GRAPH, 4);
    // `bob` belongs in p2.gram; put it in p0.gram.
    let moved = std::fs::read_to_string(dir.join("p2.gram")).unwrap();
    std::fs::remove_file(dir.join("p2.gram")).unwrap();
    put(&dir, "p0.gram", &moved);
    let o = run(&["check", s(&dir)]);
    assert_eq!(o.status.code(), Some(1));
    let err = text(&o.stderr);
    assert!(
        err.contains(
            "error[layout.misplaced]: the node `bob` is in `p0.gram` but belongs in `p2.gram`"
        ),
        "{err}"
    );
}

#[test]
fn a_merge_across_a_change_of_count_that_reuses_names_leaves_misplaced_elements() {
    // Elements of a 2-file layout kept under the names of a 4-file layout's p0 and p1.
    let two = export_layout(GRAPH, 2);
    let dir = scratch("reuse");
    put(&dir, "root.gram", &export_layout(GRAPH, 4).root);
    for (n, t) in &two.files {
        // `p0.gram` and `p1.gram` of two files are valid names of four files as well.
        put(&dir, n, t);
    }
    let o = run(&["check", s(&dir)]);
    let err = text(&o.stderr);
    // An element whose partition under 4 files differs from its partition under 2 is reported.
    let moved = ["ada", "bob", "cy"]
        .iter()
        .any(|k| partition_of(k, 4) != partition_of(k, 2));
    assert_eq!(err.contains("layout.misplaced"), moved, "{err}");
}

#[test]
fn identifier_shape_errors_are_reported_in_a_layout_directory() {
    let dir = scratch("shape");
    put(&dir, "root.gram", &export_layout(GRAPH, 1).root);
    put(
        &dir,
        "p0.gram",
        "(`a~b` {})\n(a {})\n(b {})\n(a)-[`ab`:T]->(b)\n(a)-[`b~k`:T]->(b)\n(w1.5 {})\n",
    );
    let o = run(&["check", s(&dir)]);
    assert_eq!(o.status.code(), Some(1));
    let err = text(&o.stderr);
    for c in [
        "id.tilde-in-node",
        "id.relationship-shape",
        "id.source-mismatch",
    ] {
        assert!(err.contains(&format!("error[{c}]")), "{c}: {err}");
    }
}

#[test]
fn a_layout_directory_requires_identifiers() {
    let dir = layout_dir("needs-ids", GRAPH, 1);
    put(
        &dir,
        "p0.gram",
        &format!(
            "{}\n(:Ghost)\n",
            std::fs::read_to_string(dir.join("p0.gram")).unwrap()
        ),
    );
    let o = run(&["check", s(&dir)]);
    assert_eq!(o.status.code(), Some(1));
    assert!(
        text(&o.stderr).contains("error[id.missing]"),
        "{}",
        text(&o.stderr)
    );
}

#[test]
fn a_plain_directory_gets_only_the_join_rules() {
    let dir = scratch("plain");
    put(&dir, "a.gram", "(a {})\n(:Anon)");
    put(&dir, "w1.rel.gram", "(b)");
    let o = run(&["check", s(&dir)]);
    let err = text(&o.stderr);
    // The anonymous node is not an error without a layout root; the odd file name is `file.kind`.
    assert!(!err.contains("id.missing"), "{err}");
    assert!(err.contains("file.kind"), "{err}");
    assert!(!err.contains("layout."), "{err}");
    // A file named like a partition file is an ordinary file there.
    let dir = scratch("plain2");
    put(&dir, "p0.gram", "(a {})");
    assert_eq!(run(&["check", s(&dir)]).status.code(), Some(0));
}

#[test]
fn identity_properties_do_not_apply_to_a_directory() {
    let dir = layout_dir("idprop", GRAPH, 4);
    let o = run(&["check", s(&dir), "--node-id-property", "k"]);
    assert_eq!(o.status.code(), Some(2));
}

#[test]
fn normalize_reads_a_directory_as_one_graph() {
    let dir = layout_dir("normalize", GRAPH, 4);
    let o = run(&["normalize", "--format", "multiline", s(&dir)]);
    assert_eq!(o.status.code(), Some(0), "{}", text(&o.stderr));
    let one = text(&o.stdout);
    assert!(
        one.contains("(ada:Person {") && one.contains("`bob~k1`"),
        "{one}"
    );
    assert!(!one.contains("composite-property-graph"));
    let again = scratch("normalize-again");
    put(&again, "g.gram", &one);
    let o = run(&[
        "normalize",
        "--format",
        "multiline",
        s(&again.join("g.gram")),
    ]);
    assert_eq!(text(&o.stdout), one);
    let o = run(&["normalize", s(&dir)]);
    assert_eq!(o.status.code(), Some(0), "{}", text(&o.stderr));
    assert!(text(&o.stdout).contains("(ada:Person"));
}

#[test]
fn a_directory_with_errors_loads_nothing() {
    let dir = layout_dir("noload", GRAPH, 4);
    put(&dir, "p0.gram", "(zed)\n");
    let db = scratch("noload-db").join("g");
    let o = run(&["load", s(&dir), "--db", s(&db)]);
    assert_eq!(o.status.code(), Some(2));
    assert!(
        text(&o.stderr).contains("not loaded"),
        "{}",
        text(&o.stderr)
    );
}

#[test]
fn the_new_options_have_usage_errors() {
    let d = scratch("usage");
    for args in [
        vec!["export", "--db", "x", "--files", "4"],
        vec!["export", "--db", "x", "--dir", s(&d), "--files", "100"],
        vec![
            "export",
            "--db",
            "x",
            "--dir",
            s(&d),
            "--format",
            "multiline",
        ],
        vec!["export", "--db", "x", "--dir", s(&d), "-o", "f"],
        vec![
            "export",
            "--db",
            "x",
            "--dir",
            s(&d),
            "--extension",
            "annotations",
        ],
        vec![
            "export",
            "--db",
            "x",
            "--dir",
            s(&d),
            "--identity",
            "generate",
        ],
        vec!["check", "--dir", s(&d), "x"],
    ] {
        assert_eq!(run(&args).status.code(), Some(2), "{args:?}");
    }
}

#[test]
fn export_is_the_same_bytes_every_time() {
    let a = export_layout(GRAPH, 256);
    let b = export_layout(GRAPH, 256);
    assert_eq!(a.root, b.root);
    assert_eq!(a.files, b.files);
}

#[test]
fn the_partition_vectors_of_the_collection_hold() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("conformance/layout-vectors.txt");
    let body = std::fs::read_to_string(path).unwrap();
    let mut n = 0;
    for line in body
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
    {
        let f: Vec<&str> = line.split('\t').collect();
        assert_eq!(f.len(), 4, "{line}");
        for (i, files) in [1u32, 256, 4096].into_iter().enumerate() {
            assert_eq!(
                partition_of(f[0], files).to_string(),
                f[i + 1],
                "{} at {files}",
                f[0]
            );
        }
        n += 1;
    }
    assert!(n >= 100, "{n}");
}

fn load_into(name: &str, src: &str) -> PathBuf {
    let db = scratch(&format!("{name}-db")).join("g");
    let g = scratch(&format!("{name}-src"));
    put(&g, "g.gram", src);
    let o = run(&["load", s(&g.join("g.gram")), "--db", s(&db)]);
    assert_eq!(o.status.code(), Some(0), "{}", text(&o.stderr));
    db
}

#[test]
fn export_refuses_a_root_with_elements_and_keeps_it() {
    let db = load_into("rootel", GRAPH);
    let dir = scratch("rootel");
    let root =
        "{\n  kind: \"composite-property-graph\",\n  files: 2,\n  partition: \"sha256\",\n}\n(kept)\n";
    put(&dir, "root.gram", root);
    let o = run(&["export", "--db", s(&db), "--dir", s(&dir)]);
    assert_eq!(o.status.code(), Some(2), "{}", text(&o.stderr));
    assert_eq!(
        std::fs::read_to_string(dir.join("root.gram")).unwrap(),
        root
    );
}

#[test]
fn export_refuses_a_malformed_minted_prefix() {
    let db = load_into("prefix", "(`w1.5`:Thing)\n");
    let dir = scratch("prefix");
    let o = run(&["export", "--db", s(&db), "--dir", s(&dir)]);
    assert_ne!(o.status.code(), Some(0), "{}", text(&o.stderr));
    assert!(!dir.join("root.gram").exists());
}

#[test]
fn normalize_canonical_repairs_a_directory_with_drift() {
    let dir = layout_dir("drift", GRAPH, 4);
    let one = names(&dir)
        .into_iter()
        .find(|n| n.starts_with('p') && n.ends_with(".gram"))
        .unwrap();
    let body = std::fs::read_to_string(dir.join(&one)).unwrap();
    put(&dir, &one, &body.replace('\n', "\r\n"));
    let o = run(&["check", "--format", "multiline", s(&dir)]);
    assert_eq!(o.status.code(), Some(1), "{}", text(&o.stderr));
    let o = run(&["normalize", "--format", "multiline", s(&dir)]);
    assert_eq!(o.status.code(), Some(0), "{}", text(&o.stderr));
    assert!(text(&o.stdout).contains("(ada:Person"));
}

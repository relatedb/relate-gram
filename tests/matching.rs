//! `relate-gram match` (ADR-026, spec 021).

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const TEAM: &str = r#"// The team and what it works on.
{kind: "property-graph", name: "team"}

// founder
(ada:Person {name: "Ada", born: 1815, city: "London"})
(adam:PersonAlias {name: "Adam", note: "cousin of ada"})
(grace:Person {name: "Grace", born: 1906, city: "New York"})
(cy:Person {name: "Cy", born: 1990, city: "London"})
(engine:Project {name: "Engine", city: "London"})

(ada)-[`ada~k1`:KNOWS {since: 1840}]->(grace)
(grace)-[`grace~k1`:KNOWS]->(cy)
(ada)-[`ada~w1`:WORKS_ON]->(engine)
(cy)-[`cy~w1`:WORKS_ON]->(engine)
"#;

const ADA: &str = "// founder\n(ada:Person {born: 1815, city: \"London\", name: \"Ada\"})\n";
const CY: &str = "(cy:Person {born: 1990, city: \"London\", name: \"Cy\"})\n";
const ENGINE: &str = "(engine:Project {city: \"London\", name: \"Engine\"})\n";
const GRACE: &str = "(grace:Person {born: 1906, city: \"New York\", name: \"Grace\"})\n";
const ADA_W: &str = "(ada)-[`ada~w1`:WORKS_ON]->(engine)\n";
const CY_W: &str = "(cy)-[`cy~w1`:WORKS_ON]->(engine)\n";

struct Dir(PathBuf);

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

impl Dir {
    fn new(name: &str, files: &[(&str, &str)]) -> Dir {
        let dir =
            std::env::temp_dir().join(format!("relate-gram-match-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        for (f, text) in files {
            let path = dir.join(f);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        }
        Dir(dir)
    }

    fn team(name: &str) -> Dir {
        Dir::new(name, &[("team.gram", TEAM)])
    }

    fn path(&self) -> &Path {
        &self.0
    }

    /// Status, standard output and standard error of `relate-gram ARGS`.
    fn run_with(&self, args: &[&str], stdin: &str) -> (i32, String, String) {
        let mut child = Command::new(env!("CARGO_BIN_EXE_relate-gram"))
            .current_dir(&self.0)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let _ = child.stdin.take().unwrap().write_all(stdin.as_bytes());
        let out = child.wait_with_output().unwrap();
        (
            out.status.code().unwrap(),
            String::from_utf8(out.stdout).unwrap(),
            String::from_utf8(out.stderr).unwrap(),
        )
    }

    fn run(&self, args: &[&str]) -> (i32, String, String) {
        self.run_with(args, "")
    }

    /// The output of a run that matched and reported nothing.
    fn ok(&self, args: &[&str]) -> String {
        let (status, out, err) = self.run(args);
        assert_eq!((status, err.as_str()), (0, ""), "{args:?}: {out}");
        out
    }
}

fn lines(parts: &[&str]) -> String {
    parts.concat()
}

// ---- node patterns (user story 1) -------------------------------------------------------------

#[test]
fn a_label_is_matched_whole() {
    let d = Dir::team("label");
    assert_eq!(
        d.ok(&["match", "(:Person)", "team.gram"]),
        lines(&[ADA, CY, GRACE])
    );
}

#[test]
fn a_property_is_matched_in_every_written_form() {
    let d = Dir::team("forms");
    let (s, stream, _) = d.run(&["normalize", "--lines", "team.gram"]);
    assert_eq!(s, 0);
    std::fs::write(d.path().join("stream.gram"), stream).unwrap();
    let (s, multi, _) = d.run(&["normalize", "--format", "multiline", "team.gram"]);
    assert_eq!(s, 0);
    std::fs::write(d.path().join("multi.gram"), multi).unwrap();
    assert_eq!(
        d.run(&["part", "team.gram", "--files", "4", "-o", "parts"])
            .0,
        0
    );
    let want = lines(&[ADA, CY, ENGINE]);
    for input in ["team.gram", "stream.gram", "multi.gram", "parts"] {
        assert_eq!(
            d.ok(&["match", r#"({city: "London"})"#, input]),
            want,
            "{input}"
        );
    }
}

#[test]
fn output_matched_again_is_unchanged() {
    let d = Dir::team("again");
    let out = d.ok(&["match", "(:Person)", "team.gram"]);
    std::fs::write(d.path().join("out.gram"), &out).unwrap();
    assert_eq!(d.ok(&["match", "(:Person)", "out.gram"]), out);
}

#[test]
fn no_match_writes_nothing_and_is_one() {
    let d = Dir::team("none");
    let (s, out, err) = d.run(&["match", "(:Robot)", "team.gram"]);
    assert_eq!((s, out.as_str(), err.as_str()), (1, "", ""));
}

#[test]
fn values_compare_as_cypher_compares_them() {
    let d = Dir::new(
        "values",
        &[(
            "v.gram",
            "(a {n: 1, s: \"x\", l: [1, 2], d: date`2024-01-15`, b: true})\n(b {n: 1.5, s: md`y`, l: [2, 1]})\n",
        )],
    );
    let a = "(a {b: true, d: date`2024-01-15`, l: [1, 2], n: 1, s: \"x\"})\n";
    let b = "(b {l: [2, 1], n: 1.5, s: md`y`})\n";
    for (pattern, want) in [
        ("({n: 1})", a),
        ("({n: 1.0})", a),
        ("({n: 1.5})", b),
        (r#"({s: "y"})"#, b),
        ("({s: sql`y`})", b),
        ("({l: [1, 2]})", a),
        ("({l: [1.0, 2.0]})", a),
        ("({d: date`2024-01-15`})", a),
        ("({b: true})", a),
    ] {
        assert_eq!(d.ok(&["match", pattern, "v.gram"]), want, "{pattern}");
    }
    for pattern in [
        r#"({n: "1"})"#,
        r#"({d: "2024-01-15"})"#,
        r#"({b: "true"})"#,
        "({l: [1]})",
        "({d: date`2024-01-16`})",
        "({n: 1, s: md`y`})",
    ] {
        assert_eq!(d.run(&["match", pattern, "v.gram"]).0, 1, "{pattern}");
    }
}

#[test]
fn multiline_output() {
    let d = Dir::team("multiline");
    assert_eq!(
        d.ok(&["match", "--format", "multiline", "(:Project)", "team.gram"]),
        "(engine:Project {\n  city: \"London\",\n  name: \"Engine\",\n})\n"
    );
}

#[test]
fn a_bad_pattern_is_a_usage_error_with_its_position() {
    let d = Dir::team("bad-pattern");
    for (pattern, at) in [
        ("(a)-->(b)-->(c)", "pattern:1:1"),
        ("{kind: \"x\"}", "pattern:1:1"),
        ("[a:T | (b)]", "pattern:1:1"),
        ("(a)<-->(b)", "pattern:1:4"),
        ("({city: London})", "pattern:1:9"),
        ("({city: null})", "pattern:1:9"),
        ("(a)-[a]->(b)", "pattern:1:"),
        ("(a:Person)-->(a:Project)", "pattern:1:"),
        ("(a), (b)", "pattern:1:4"),
        ("(a", "pattern:1:"),
        ("@x(1) (a)", "pattern:1:1"),
        ("/* not a gram comment */ (a)", "pattern:1:1"),
    ] {
        let (s, out, err) = d.run(&["match", pattern, "team.gram"]);
        assert_eq!((s, out.as_str()), (2, ""), "{pattern}: {err}");
        assert!(err.contains(at), "{pattern}: {err}");
    }
}

#[test]
fn patterns_are_limited() {
    let d = Dir::team("limits");
    std::fs::write(d.path().join("many.gram"), "()\n".repeat(1001)).unwrap();
    std::fs::write(d.path().join("thousand.gram"), "()\n".repeat(1000)).unwrap();
    std::fs::write(
        d.path().join("long.gram"),
        format!("({{a: \"{}\"}})", "x".repeat(65536)),
    )
    .unwrap();
    assert_eq!(d.run(&["match", "-f", "thousand.gram", "team.gram"]).0, 0);
    for f in ["many.gram", "long.gram"] {
        let (s, out, err) = d.run(&["match", "-f", f, "team.gram"]);
        assert_eq!((s, out.as_str()), (2, ""), "{f}: {err}");
    }
    std::fs::write(d.path().join("empty.gram"), "// nothing\n").unwrap();
    assert_eq!(d.run(&["match", "-f", "empty.gram", "team.gram"]).0, 2);
}

#[test]
fn other_options_are_refused() {
    let d = Dir::team("options");
    for args in [
        &["match", "()"][..],
        &["match", "--extension", "annotations", "()", "team.gram"],
        &["match", "--node-id-property", "name", "()", "team.gram"],
        &[
            "match",
            "--relationship-id-property",
            "name",
            "()",
            "team.gram",
        ],
        &["match", "--db", "db", "()", "team.gram"],
        &["match", "--join", "()", "team.gram"],
        &["match", "-n", "-c", "()", "team.gram"],
        &["match", "-q", "-l", "()", "team.gram"],
        &["match", "-n", "--format", "lines", "()", "team.gram"],
        &["match", "-c", "--empty-ends", "()", "team.gram"],
        &["match", "-", "-"][..],
        &["match", "-e", "()", "-", "-"],
        &["match", "-f", "-", "-"],
        &["check", "-c", "team.gram"],
        &["check", "-e", "()", "team.gram"],
        &["check", "--id", "a", "team.gram"],
        &["check", "--empty-ends", "team.gram"],
    ] {
        let (s, out, _) = d.run(args);
        assert_eq!((s, out.as_str()), (2, ""), "{args:?}");
    }
    let (s, out, _) = d.run(&["match", "--help"]);
    assert_eq!(s, 0);
    assert!(out.contains("relate-gram match"), "{out}");
}

// ---- relationship patterns (user story 2) -----------------------------------------------------

const LONDON_WORK: &str = r#"(:Person {city: "London"})-[:WORKS_ON]->(:Project)"#;

#[test]
fn a_relationship_comes_with_its_ends() {
    let d = Dir::team("rel");
    let out = d.ok(&["match", LONDON_WORK, "team.gram"]);
    assert_eq!(out, lines(&[ADA, ADA_W, CY, CY_W, ENGINE]));
    std::fs::write(d.path().join("out.gram"), &out).unwrap();
    assert_eq!(d.run(&["check", "--join", "out.gram"]).0, 0);
}

#[test]
fn direction_and_type() {
    let d = Dir::team("direction");
    let all = d.ok(&["match", "()-[:KNOWS]->()", "team.gram"]);
    assert_eq!(d.ok(&["match", "()<-[:KNOWS]-()", "team.gram"]), all);
    assert_eq!(d.ok(&["match", "()-[:KNOWS]-()", "team.gram"]), all);
    assert_eq!(
        d.run(&["match", "(:Project)-[:WORKS_ON]->(:Person)", "team.gram"])
            .0,
        1
    );
    assert_eq!(
        d.ok(&[
            "match",
            "(:Project)-[:WORKS_ON]-(:Person {name: \"Cy\"})",
            "team.gram"
        ]),
        lines(&[CY, CY_W, ENGINE])
    );
    assert_eq!(
        d.ok(&["match", "()-[{since: 1840}]->()", "team.gram"]),
        d.ok(&[
            "match",
            "(ada)-[r]->(:Person {name: \"Grace\"})",
            "team.gram"
        ])
    );
    // No type given: every relationship.
    assert_eq!(
        d.ok(&["match", "-c", "()-->()", "team.gram"]),
        "8\n" // 4 relationships, and ada, grace, cy, engine
    );
}

#[test]
fn several_patterns_are_united() {
    let d = Dir::team("union");
    std::fs::write(
        d.path().join("p.gram"),
        "// people\n(:Person)\n(:Project)\n",
    )
    .unwrap();
    let want = lines(&[ADA, CY, ENGINE, GRACE]);
    assert_eq!(d.ok(&["match", "-f", "p.gram", "team.gram"]), want);
    assert_eq!(
        d.ok(&[
            "match",
            "-e",
            "(:Person)",
            "-e",
            "(:Project) ({name: \"Ada\"})",
            "team.gram"
        ]),
        want
    );
    let (s, out, err) = d.run_with(&["match", "-f", "-", "team.gram"], "(:Project)");
    assert_eq!((s, out.as_str(), err.as_str()), (0, ENGINE, ""));
}

#[test]
fn a_repeated_variable_is_one_element() {
    let d = Dir::new(
        "loop",
        &[("l.gram", "(a:N)\n(b:N)\n(a)-[r:T]->(a)\n(a)-[s:T]->(b)\n")],
    );
    assert_eq!(
        d.ok(&["match", "(x)-->(x)", "l.gram"]),
        "(a:N)\n(a)-[r:T]->(a)\n"
    );
}

#[test]
fn anonymous_elements() {
    let d = Dir::new(
        "anon",
        &[(
            "p.gram",
            "(a:A)\n(c:C)\n(a)-[:T]->(:B {k: 1})-[:U]->(c)\n(:Lone)\n",
        )],
    );
    // Both hops match: the path stays joined through the anonymous node.
    assert_eq!(
        d.ok(&["match", "()-->()", "p.gram"]),
        "(a:A)\n(c:C)\n(a)-[:T]->(:B {k: 1})-[:U]->(c)\n"
    );
    assert_eq!(
        d.ok(&["match", "()-[:U]->()", "p.gram"]),
        "(c:C)\n(:B {k: 1})-[:U]->(c)\n"
    );
    assert_eq!(d.ok(&["match", "(:Lone)", "p.gram"]), "(:Lone)\n");
    assert_eq!(d.ok(&["match", "(:B)", "p.gram"]), "(:B {k: 1})\n");
}

#[test]
fn comments_follow_their_elements() {
    let d = Dir::new(
        "comments",
        &[(
            "c.gram",
            "// about a\n(a:A {k: 1}) // trailing a\n// about r\n(a)-[r:T]->(b:B)\n// the end\n",
        )],
    );
    let out = d.ok(&["match", "()-[:T]->()", "c.gram"]);
    for c in ["// about a", "// trailing a", "// about r"] {
        assert!(out.contains(c), "{c}: {out}");
    }
    assert!(!out.contains("the end"), "{out}");
}

// ---- damaged input (user story 3) -------------------------------------------------------------

/// Status 2, the output, and the codes reported.
fn damaged(d: &Dir, args: &[&str]) -> (String, String) {
    let (s, out, err) = d.run(args);
    assert_eq!(s, 2, "{args:?}: {out}{err}");
    (out, err)
}

#[test]
fn a_dropped_node_definition_is_searched() {
    let d = Dir::new(
        "dup-node",
        &[("d.gram", "(a:P {v: 1})\n// second\n(a:Q {v: 2}) // tail\n")],
    );
    let (out, err) = damaged(&d, &["match", "(:Q)", "d.gram"]);
    assert_eq!(out, "(a:P {v: 1})\n// second\n// tail\n(a:Q {v: 2})\n");
    assert!(err.contains("id.duplicate-definition"), "{err}");
    let (out, _) = damaged(&d, &["match", "-n", "(:Q)", "d.gram"]);
    assert_eq!(out, "d.gram:1:1\ta\nd.gram:3:1\ta\n");
    let (out, _) = damaged(&d, &["match", "-c", "(:Q)", "d.gram"]);
    assert_eq!(out, "1\n");
    // No one definition satisfies both.
    assert_eq!(d.run(&["match", "(:Q {v: 1})", "d.gram"]).1, "");
}

#[test]
fn a_dropped_relationship_is_searched() {
    let d = Dir::new(
        "dup-rel",
        &[(
            "d.gram",
            "(a:A)\n(b:B)\n(a)-[r:T {v: 1}]->(b)\n// other\n(b)-[r:T {v: 2}]->(a)\n",
        )],
    );
    let (out, err) = damaged(&d, &["match", "()-[{v: 2}]->()", "d.gram"]);
    assert_eq!(
        out,
        "(a:A)\n(b:B)\n(a)-[r:T {v: 1}]->(b)\n// other\n(b)-[r:T {v: 2}]->(a)\n"
    );
    assert!(err.contains("id."), "{err}");
    let (out, _) = damaged(&d, &["match", "-n", "()-[{v: 2}]->()", "d.gram"]);
    assert_eq!(
        out,
        "d.gram:1:1\ta\nd.gram:2:1\tb\nd.gram:3:4\tr\nd.gram:5:4\tr\n"
    );
}

#[test]
fn a_dropped_relationship_with_inline_ends() {
    let d = Dir::new(
        "dup-inline",
        &[(
            "d.gram",
            "(a:A)\n(a)-[r:T]->(b:B)\n(a:A2)-[r:U {k: 1}]->(c:C)\n",
        )],
    );
    let (out, _) = damaged(&d, &["match", "(:C)", "d.gram"]);
    assert_eq!(out, "(c:C)\n");
    let (out, _) = damaged(&d, &["match", "()-[:U]->()", "d.gram"]);
    for want in [
        "(a:A)\n",
        "(a:A2)\n",
        "(b:B)\n",
        "(c:C)\n",
        "(a)-[r:T]->(b)\n",
        "(a)-[r:U {k: 1}]->(c)\n",
    ] {
        assert!(out.contains(want), "{want}: {out}");
    }
}

#[test]
fn relationships_on_a_dropped_node_are_not_lost() {
    let d = Dir::new(
        "cascade",
        &[(
            "d.gram",
            "(a:P)\n(c:C)\n(d:D)\n(c)-[s:U]->(a:X)-[t:V]->(d)\n",
        )],
    );
    let (out, err) = damaged(&d, &["match", "()-[:V]->()", "d.gram"]);
    assert_eq!(out, "(a:P)\n(a:X)\n(d:D)\n(a)-[t:V]->(d)\n");
    assert!(err.contains("id.duplicate-definition"), "{err}");
    let (out, _) = damaged(&d, &["match", "-n", "()-[:U]->()", "d.gram"]);
    assert!(out.contains("d.gram:4:4\ts\n"), "{out}");
}

#[test]
fn undefined_references_stay_bare() {
    let d = Dir::new("undefined", &[("u.gram", "(a:A)\n(a)-[r:T]->(z)\n")]);
    let (out, err) = damaged(&d, &["match", "()-[:T]->()", "u.gram"]);
    assert_eq!(out, "(a:A)\n(a)-[r:T]->(z)\n");
    assert!(err.contains("id.undefined-reference"), "{err}");
    let (out, _) = damaged(&d, &["match", "(z)", "u.gram"]);
    assert_eq!(out, "(a:A)\n(z)\n");
    assert_eq!(damaged(&d, &["match", "(:Z)", "u.gram"]).0, "");
    let (out, _) = damaged(&d, &["match", "-c", "()", "u.gram"]);
    assert_eq!(out, "2\n");
}

#[test]
fn a_file_with_another_error_is_not_searched() {
    let d = Dir::new(
        "unsearched",
        &[
            ("good.gram", "(g:P)\n"),
            ("syntax.gram", "(s:P\n"),
            ("word.gram", "(w:P {c: London})\n"),
            ("kind.gram", "(k:P)\n(a)-[k:T]->(b)\n"),
            ("hidden.gram", "(h:P)\n(h:P {c: London})\n"),
        ],
    );
    for bad in ["syntax.gram", "word.gram", "kind.gram", "hidden.gram"] {
        let (out, err) = damaged(&d, &["match", "(:P)", bad, "good.gram"]);
        assert_eq!(out, "(g:P)\n", "{bad}");
        assert!(err.contains(bad), "{bad}: {err}");
    }
}

#[test]
fn a_kind_conflict_across_files_is_searched() {
    let d = Dir::new(
        "cross-kind",
        &[
            ("one.gram", "(x:P)\n"),
            ("two.gram", "(a:A)\n(b:B)\n(a)-[x:T]->(b)\n"),
        ],
    );
    let (out, err) = damaged(
        &d,
        &[
            "match",
            "-c",
            "-e",
            "(:P)",
            "-e",
            "()-[:T]->()",
            "one.gram",
            "two.gram",
        ],
    );
    assert_eq!(out, "4\n");
    assert!(err.contains("id.kind-conflict"), "{err}");
}

#[test]
fn a_directory_is_one_graph() {
    let d = Dir::new(
        "dir",
        &[
            ("g/one.gram", "(a:A)\n"),
            ("g/two.gram", "(b:B)\n(a)-[r:T]->(b)\n"),
        ],
    );
    assert_eq!(
        d.ok(&["match", "()-[:T]->()", "g"]),
        "(a:A)\n(b:B)\n(a)-[r:T]->(b)\n"
    );
    let (out, err) = damaged(&d, &["match", "()-[:T]->()", "g/two.gram"]);
    assert_eq!(out, "(b:B)\n(a)-[r:T]->(b)\n");
    assert!(err.contains("id.undefined-reference"), "{err}");
}

// ---- locations, count, files, quiet (user story 4) --------------------------------------------

#[test]
fn locations_count_files_quiet() {
    let d = Dir::new(
        "report",
        &[
            ("g/one.gram", "// é\n(a:A)\n"),
            ("g/two.gram", "(b:B)  (:A)\n(a)-[:T]->(b)\n"),
        ],
    );
    assert_eq!(
        d.ok(&["match", "-n", "(:A)", "g"]),
        "g/one.gram:2:1\ta\ng/two.gram:1:8\n"
    );
    assert_eq!(d.ok(&["match", "-c", "(:A)", "g"]), "2\n");
    assert_eq!(
        d.ok(&["match", "--files-with-matches", "(:B)", "g"]),
        "g/two.gram\n"
    );
    assert_eq!(d.ok(&["match", "-q", "(:A)", "g"]), "");
    let (s, out, _) = d.run(&["match", "-c", "(:Z)", "g"]);
    assert_eq!((s, out.as_str()), (1, "0\n"));
    let (s, out, _) = d.run(&["match", "--locations", "(:Z)", "g"]);
    assert_eq!((s, out.as_str()), (1, ""));
    let (s, out, err) = d.run_with(&["match", "-l", "(:A)", "-"], "(:A)\n");
    assert_eq!((s, out.as_str(), err.as_str()), (0, "-\n", ""));
    let (s, out, _) = d.run_with(&["match", "-n", "(:A)", "-"], "(x:A)\n");
    assert_eq!((s, out.as_str()), (0, "-:1:1\tx\n"));
}

#[test]
fn quiet_still_exits_two_for_a_problem() {
    let d = Dir::new("quiet", &[("u.gram", "(a:A)\n(a)-[:T]->(z)\n")]);
    let (out, _) = damaged(&d, &["match", "-q", "(:A)", "u.gram"]);
    assert_eq!(out, "");
}

#[test]
fn output_to_a_file() {
    let d = Dir::team("output");
    assert_eq!(
        d.ok(&["match", "-o", "out.gram", "(:Project)", "team.gram"]),
        ""
    );
    assert_eq!(
        std::fs::read_to_string(d.path().join("out.gram")).unwrap(),
        ENGINE
    );
    assert_eq!(
        d.run(&["match", "-o", "out.gram", "(:Z)", "team.gram"]).0,
        1
    );
    assert_eq!(
        std::fs::read_to_string(d.path().join("out.gram")).unwrap(),
        ""
    );
    let (s, _, err) = d.run(&["match", "-o", "no/such/out", "(:Project)", "team.gram"]);
    assert_eq!(s, 2, "{err}");
    assert_eq!(d.run(&["match", "()", "missing.gram"]).0, 2);
}

// ---- identifiers and empty ends (user story 5) ------------------------------------------------

#[test]
fn an_id_selects_an_element() {
    let d = Dir::team("id");
    assert_eq!(d.ok(&["match", "--id", "ada", "team.gram"]), ADA);
    assert_eq!(
        d.ok(&["match", "--id", "cy~w1", "team.gram"]),
        lines(&[CY, CY_W, ENGINE])
    );
    assert_eq!(
        d.ok(&["match", "--id", "ada", "--id", "nobody", "team.gram"]),
        ADA
    );
    let (s, out, _) = d.run(&["match", "--id", "nobody", "team.gram"]);
    assert_eq!((s, out.as_str()), (1, ""));
    assert_eq!(
        d.ok(&["match", "-e", "(:Project)", "--id", "ada", "team.gram"]),
        lines(&[ADA, ENGINE])
    );
}

#[test]
fn empty_ends() {
    let d = Dir::team("empty-ends");
    assert_eq!(
        d.ok(&["match", "--empty-ends", "--id", "cy~w1", "team.gram"]),
        "(cy {})\n(cy)-[`cy~w1`:WORKS_ON]->(engine)\n(engine {})\n"
    );
    // A node that a node pattern or --id selects stays whole.
    let out = d.ok(&[
        "match",
        "--empty-ends",
        "-e",
        "(:Project)",
        "-e",
        "()-[:WORKS_ON]->()",
        "--id",
        "cy",
        "team.gram",
    ]);
    assert!(
        out.contains(CY) && out.contains(ENGINE) && out.contains("(ada {})\n"),
        "{out}"
    );
}

#[test]
fn empty_anonymous_ends() {
    let d = Dir::new(
        "empty-anon",
        &[("p.gram", "(a:A)\n(a)-[:T]->(:B {k: 1})-[:U]->(a)\n")],
    );
    assert_eq!(
        d.ok(&["match", "--empty-ends", "()-->()", "p.gram"]),
        "(a {})\n(a)-[:T]->()-[:U]->(a)\n"
    );
}

#[test]
fn a_location_record_stays_one_line_with_one_tab() {
    let d = Dir::new("escape", &[("t.gram", "(`a\\tb\\nc`:A)\n")]);
    assert_eq!(
        d.ok(&["match", "-n", "(:A)", "t.gram"]),
        "t.gram:1:1\ta\\tb\\nc\n"
    );
}

#[test]
fn an_unterminated_comment_is_refused() {
    let d = Dir::new("unterminated", &[("g.gram", "(:A)\n")]);
    for (pattern, place) in [
        ("() /** unclosed", "pattern:1:4"),
        ("/** unclosed", "pattern:1:1"),
        ("(a /** unclosed", "pattern:1:"),
    ] {
        let (status, out, err) = d.run(&["match", pattern, "g.gram"]);
        assert_eq!((status, out.as_str()), (2, ""), "{pattern}: {err}");
        assert!(err.contains(place), "{pattern}: {err}");
    }
}

#[test]
fn the_library_refuses_too_many_patterns_and_returns_no_part_of_them() {
    let max = relate_gram::matching::MAX_PATTERNS;
    let parse = |n: usize| relate_gram::matching::parse_patterns(&"()\n".repeat(n));
    assert_eq!(parse(max).map(|p| p.len()).ok(), Some(max));
    for n in [max + 1, max + 2] {
        let errors = parse(n).expect_err("over the limit");
        assert_eq!(errors[0].code, "match.pattern");
    }
}

//! `match` against Relate (ADR-026 section 2.3, SC-003): the same fixtures are loaded and queried,
//! and both must select the same elements. Relate decides where the two disagree.

mod common;

use common::{fresh_db, run};
use relate::Value;
use relate_gram::matching::{parse_patterns, search, Query};
use relate_gram::settings::LoadSettings;
use relate_gram::Input;
use std::collections::BTreeSet;

/// The identifiers `match` finds for `pattern` in `data`.
fn matched(data: &str, pattern: &str) -> BTreeSet<String> {
    let query = Query {
        patterns: parse_patterns(pattern).unwrap_or_else(|e| panic!("{pattern}: {e:?}")),
        ..Query::default()
    };
    let inputs = [Input {
        name: "data.gram",
        bytes: data.as_bytes(),
    }];
    let found = search(&inputs, &LoadSettings::default(), &query).unwrap();
    assert!(found.diagnostics.is_empty(), "{:?}", found.diagnostics);
    found.locations.into_iter().filter_map(|l| l.id).collect()
}

fn ids(rows: Vec<Vec<Value>>) -> BTreeSet<String> {
    rows.into_iter()
        .flatten()
        .map(|v| match v {
            Value::String(s) => s.to_string(),
            other => panic!("not an identifier: {other:?}"),
        })
        .collect()
}

const VALUES: &[&str] = &[
    "1",
    "1.0",
    "1.5",
    "-0.0",
    "0",
    "9007199254740993",
    "9007199254740992.0",
    "true",
    "false",
    "\"1\"",
    "\"x\"",
    "md`x`",
    "sql`x`",
    "\"true\"",
    "\"2024-01-15\"",
    "[1, 2]",
    "[1.0, 2.0]",
    "[2, 1]",
    "[1]",
    "[\"x\"]",
    "date`2024-01-15`",
    "date`2024-01-16`",
    "localtime`10:30`",
    "localtime`10:30:00.000`",
    "time`10:30:00Z`",
    "time`10:30:00+00:00`",
    "time`11:30:00+01:00`",
    "localdatetime`2024-01-15T10:30`",
    "datetime`2024-01-15T10:30:00Z`",
    "datetime`2024-01-15T10:30:00+00:00`",
    "datetime`2024-01-15T11:30:00+01:00`",
    "datetime`2024-01-15T11:30:00+01:00[Europe/Paris]`",
    "duration`P1D`",
    "duration`PT24H`",
    "duration`P1Y`",
    "duration`P12M`",
    "duration`PT1H`",
    "duration`PT60M`",
    "point`SRID=4326;30.0 10`",
    "point`SRID=4326;30 10`",
    "point`SRID=7203;30 10`",
    "uuid`123e4567-e89b-12d3-a456-426614174000`",
    "uuid`123E4567-E89B-12D3-A456-426614174000`",
    "\"123e4567-e89b-12d3-a456-426614174000\"",
];

#[test]
fn values_are_equal_when_relate_says_so() {
    let data: String = VALUES
        .iter()
        .enumerate()
        .map(|(i, v)| format!("(n{i}:V {{v: {v}}})\n"))
        .collect();
    let probes: String = VALUES
        .iter()
        .enumerate()
        .map(|(i, v)| format!("(p{i}:Probe {{v: {v}}})\n"))
        .collect();
    let (_db, mut conn) = fresh_db();
    let load = format!("{data}{probes}");
    relate_gram::load(&mut conn, load.as_bytes(), &LoadSettings::default())
        .unwrap_or_else(|e| panic!("{:?}", e.diagnostics));
    let mut differences = Vec::new();
    for (i, value) in VALUES.iter().enumerate() {
        let relate = ids(run(
            &mut conn,
            &format!("MATCH (p:Probe), (n:V) WHERE p.`@id` = 'p{i}' AND n.v = p.v RETURN n.`@id`"),
        ));
        let ours = matched(&data, &format!("({{v: {value}}})"));
        if relate != ours {
            differences.push(format!("{value}: Relate {relate:?}, match {ours:?}"));
        }
    }
    assert!(differences.is_empty(), "{}", differences.join("\n"));
}

const GRAPH: &str = r#"(a:Person:Admin {name: "Ada", born: 1815, city: "London"})
(b:Person {name: "Bo", city: "Paris"})
(c:Project {name: "Engine", city: "London"})
(d:Person)
(a)-[k1:KNOWS {since: 1840}]->(b)
(b)-[k2:KNOWS]->(a)
(a)-[w1:WORKS_ON]->(c)
(c)-[s1:SELF]->(c)
(d)-[k3:KNOWS {since: 1840.0}]->(d)
"#;

#[test]
fn shapes_select_what_cypher_selects() {
    let (_db, mut conn) = fresh_db();
    relate_gram::load(&mut conn, GRAPH.as_bytes(), &LoadSettings::default())
        .unwrap_or_else(|e| panic!("{:?}", e.diagnostics));
    let nodes = [
        ("()", "(n)"),
        ("(:Person)", "(n:Person)"),
        ("(:Person:Admin)", "(n:Person:Admin)"),
        (
            r#"(:Person {city: "London"})"#,
            "(n:Person {city: 'London'})",
        ),
        ("(x)", "(n)"),
    ];
    for (pattern, cypher) in nodes {
        let relate = ids(run(&mut conn, &format!("MATCH {cypher} RETURN n.`@id`")));
        assert_eq!(matched(GRAPH, pattern), relate, "{pattern}");
    }
    let relationships = [
        ("()-->()", "(a)-[r]->(b)"),
        ("()--()", "(a)-[r]-(b)"),
        ("()<-[:KNOWS]-()", "(a)<-[r:KNOWS]-(b)"),
        (
            "(:Person)-[:KNOWS]->(:Admin)",
            "(a:Person)-[r:KNOWS]->(b:Admin)",
        ),
        ("(:Admin)-[:KNOWS]-()", "(a:Admin)-[r:KNOWS]-(b)"),
        ("()-[{since: 1840}]->()", "(a)-[r {since: 1840}]->(b)"),
        ("(x)-->(x)", "(a)-[r]->(a)"),
        ("(x:Person)-[r]-(x)", "(a:Person)-[r]-(a)"),
        (
            r#"()-[:WORKS_ON]->({city: "London"})"#,
            "(a)-[r:WORKS_ON]->(b {city: 'London'})",
        ),
        ("(:Project)-[:KNOWS]->()", "(a:Project)-[r:KNOWS]->(b)"),
    ];
    for (pattern, cypher) in relationships {
        // A pattern that repeats a variable has no second end.
        let second = if cypher.contains("(b") { "b" } else { "a" };
        let relate = ids(run(
            &mut conn,
            &format!("MATCH {cypher} RETURN [a.`@id`, {second}.`@id`, r.`@id`] AS x"),
        )
        .into_iter()
        .flat_map(|row| match row.into_iter().next() {
            Some(Value::List(items)) => items.iter().map(|v| vec![v.clone()]).collect(),
            _ => Vec::new(),
        })
        .collect());
        assert_eq!(matched(GRAPH, pattern), relate, "{pattern}");
    }
}

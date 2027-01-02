//! `match` (ADR-026): patterns written as gram, matched over gram text, answered in gram. No
//! database is involved.

mod graph;
mod pattern;

use crate::canonical::{self, Document, End, Node, OutputForm, TextFormat, Unit};
use crate::diagnostics::code;
use crate::settings::LoadSettings;
use crate::strict::{self, Input, SetDiagnostic, SetOptions};
use crate::typed::Tag;
use gram_value::Value;
use graph::{Graph, Key, NodeDef, RelDef};
use pattern::NodePattern;
pub use pattern::{parse_patterns, Pattern, MAX_PATTERNS, MAX_PATTERN_BYTES};
use std::collections::{BTreeMap, BTreeSet};

/// What to look for and how to write it.
#[derive(Clone, Debug, Default)]
pub struct Query {
    pub patterns: Vec<Pattern>,
    /// Identifiers of elements to select as well (`--id`).
    pub ids: Vec<String>,
    /// Write a node that is only an end of a matched relationship with no content.
    pub empty_ends: bool,
    /// One element per line when `None`.
    pub format: Option<TextFormat>,
}

/// Where a matched definition is written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Location {
    pub input: usize,
    pub line: usize,
    pub column: usize,
    pub id: Option<String>,
}

/// What a search found.
#[derive(Clone, Debug, Default)]
pub struct Found {
    /// The problems of the inputs, by input and position.
    pub diagnostics: Vec<SetDiagnostic>,
    /// The matched elements, each counted once.
    pub count: usize,
    /// Every matched definition, by input and position.
    pub locations: Vec<Location>,
    /// The matched elements as gram; empty when nothing matched.
    pub text: String,
}

/// Values as Cypher's equality has them (ADR-026 section 2.3): numbers by value, a string whatever
/// its text tag, a typed value by type and content, arrays item by item.
fn equal(a: &Value, b: &Value) -> bool {
    use Value::{Array, Boolean, Decimal, Integer, String, Tagged};
    let text = |v: &Value| match v {
        String(s) => Some(s.to_string()),
        Tagged(t) if crate::typed::TEXT_TAGS.contains(&t.tag()) => Some(t.content().to_string()),
        _ => None,
    };
    let whole = |i: i64, f: f64| f.fract() == 0.0 && f as i128 == i128::from(i);
    match (a, b) {
        (Integer(x), Integer(y)) => x == y,
        (Decimal(x), Decimal(y)) => x.get() == y.get(),
        (Integer(i), Decimal(d)) | (Decimal(d), Integer(i)) => whole(*i, d.get()),
        (Boolean(x), Boolean(y)) => x == y,
        (Array(x), Array(y)) => {
            let (x, y): (Vec<_>, Vec<_>) = (x.iter().collect(), y.iter().collect());
            x.len() == y.len() && x.iter().zip(&y).all(|(x, y)| equal(x, y))
        }
        (Tagged(x), Tagged(y)) if x.tag() == "duration" && y.tag() == "duration" => {
            span_of(x.content()).is_some_and(|a| Some(a) == span_of(y.content()))
        }
        (Tagged(x), Tagged(y)) if Tag::from_name(x.tag()).is_some() => {
            x.tag() == y.tag() && x.content() == y.content()
        }
        _ => matches!((text(a), text(b)), (Some(x), Some(y)) if x == y),
    }
}

/// A duration as Relate holds and compares it: months, days and nanoseconds, each summed on its
/// own, so that `P1Y` equals `P12M` and `PT1H` equals `PT60M`, and `P1D` differs from `PT24H`.
fn span_of(content: &str) -> Option<(i128, i128, i128)> {
    let found = gram_value::tags::interpret_tag("duration", content).ok()??;
    let gram_value::tags::Typed::Duration(d) = found.typed else {
        return None;
    };
    let n = |part: Option<i64>| i128::from(part.unwrap_or(0));
    let seconds = d.seconds.map_or(0, |s| {
        let nanos = i128::from(s.whole) * 1_000_000_000 + i128::from(s.nanos);
        if s.negative {
            -nanos
        } else {
            nanos
        }
    });
    Some((
        n(d.years) * 12 + n(d.months),
        n(d.days),
        (n(d.hours) * 3600 + n(d.minutes) * 60) * 1_000_000_000 + seconds,
    ))
}

fn holds(wanted: &[(String, Value)], held: &[(String, Value)]) -> bool {
    wanted
        .iter()
        .all(|(k, v)| held.iter().any(|(key, value)| key == k && equal(v, value)))
}

/// Whether one definition of a node satisfies the whole of `p`. A node that nothing defines
/// satisfies only a pattern that asks nothing.
fn node_matches(p: &NodePattern, defs: &[NodeDef]) -> bool {
    if defs.is_empty() {
        return p.labels.is_empty() && p.props.is_empty();
    }
    defs.iter()
        .any(|d| p.labels.iter().all(|l| d.labels.contains(l)) && holds(&p.props, &d.props))
}

/// Whether the definition `d`, whose end nodes are defined by `start` and `end`, satisfies the
/// relationship pattern `p`.
fn rel_matches(p: &Pattern, d: &RelDef, start: &[NodeDef], end: &[NodeDef]) -> bool {
    let Some(want) = &p.rel else { return false };
    let ends = |a: &[NodeDef], b: &[NodeDef]| {
        (want.start != want.end || d.start == d.end)
            && node_matches(&p.nodes[want.start], a)
            && node_matches(&p.nodes[want.end], b)
    };
    want.ty.as_ref().is_none_or(|t| d.ty.as_ref() == Some(t))
        && holds(&want.props, &d.props)
        && (ends(start, end) || (!want.directed && ends(end, start)))
}

impl Graph {
    fn definitions(&self, key: &Key) -> &[NodeDef] {
        self.nodes.get(key).map(Vec::as_slice).unwrap_or_default()
    }

    /// The matched nodes, each with whether it is selected in its own right and not only as an
    /// end, and the matched relationships.
    fn select(&self, query: &Query) -> (BTreeMap<Key, bool>, BTreeSet<Key>) {
        let mut nodes: BTreeMap<Key, bool> = BTreeMap::new();
        let mut rels: BTreeSet<Key> = BTreeSet::new();
        // Each element is looked at once, until one pattern takes it.
        let (alone, joined): (Vec<&Pattern>, Vec<&Pattern>) =
            query.patterns.iter().partition(|p| p.rel.is_none());
        for (key, defs) in &self.nodes {
            if alone.iter().any(|p| node_matches(&p.nodes[0], defs)) {
                nodes.insert(key.clone(), true);
            }
        }
        for (key, rel) in &self.rels {
            let matched = !joined.is_empty()
                && rel.written().any(|d| {
                    let (start, end) = (self.definitions(&d.start), self.definitions(&d.end));
                    joined.iter().any(|p| rel_matches(p, d, start, end))
                });
            if matched {
                rels.insert(key.clone());
            }
        }
        for id in &query.ids {
            let key = Key::Id(id.clone());
            if self.nodes.contains_key(&key) {
                nodes.insert(key.clone(), true);
            }
            if self.rels.contains_key(&key) {
                rels.insert(key);
            }
        }
        for key in &rels {
            for d in self.rels[key].written() {
                for end in [&d.start, &d.end] {
                    nodes.entry(end.clone()).or_insert(false);
                }
            }
        }
        (nodes, rels)
    }

    /// The result as the writer takes it.
    fn document(
        &self,
        nodes: &BTreeMap<Key, bool>,
        rels: &BTreeSet<Key>,
        empty_ends: bool,
    ) -> Document {
        let emptied = |key: &Key| empty_ends && nodes.get(key) == Some(&false);
        let empty = |n: &Node, defined: bool| Node {
            labels: Vec::new(),
            props: Vec::new(),
            defined,
            ..n.clone()
        };
        let mut written: Vec<&RelDef> = rels.iter().flat_map(|k| self.rels[k].written()).collect();
        written.sort_by_key(|d| (d.chain, d.hop));
        let ends: BTreeSet<&Key> = written.iter().flat_map(|d| [&d.start, &d.end]).collect();

        // Node statements, in the order they are written in the sources.
        let mut statements: Vec<(graph::At, Unit)> = Vec::new();
        let mut undefined: Vec<Unit> = Vec::new();
        for key in nodes.keys() {
            // An anonymous end is written inside its relationship.
            if matches!(key, Key::Anon(..)) && ends.contains(key) {
                continue;
            }
            let defs = self.definitions(key);
            match defs.first() {
                Some(first) if emptied(key) => {
                    statements.push((first.at, Unit::Node(empty(&first.written, true))))
                }
                Some(_) => {
                    statements.extend(defs.iter().map(|d| (d.at, Unit::Node(d.written.clone()))))
                }
                None if !ends.contains(key) => undefined.push(Unit::Node(Node {
                    id: key.id().map(str::to_string),
                    ..Node::default()
                })),
                None => {}
            }
        }
        statements.sort_by_key(|(at, _)| *at);
        let mut units: Vec<Unit> = statements.into_iter().map(|(_, u)| u).collect();
        units.extend(undefined);

        let end_of = |key: &Key| match key {
            Key::Id(id) => End::Id(id.clone()),
            Key::Anon(..) => {
                let node = self
                    .nodes
                    .get(key)
                    .and_then(|d| d.first())
                    .map(|d| d.written.clone())
                    .unwrap_or_default();
                End::Anon(if emptied(key) {
                    empty(&node, false)
                } else {
                    node
                })
            }
        };
        let mut i = 0;
        while i < written.len() {
            // Hops that follow each other in one statement stay joined.
            let mut j = i;
            while j + 1 < written.len()
                && written[j + 1].chain == written[j].chain
                && written[j + 1].hop == written[j].hop + 1
            {
                j += 1;
            }
            if i == j {
                let d = written[i];
                let mut hop = d.written.clone();
                hop.backward = false;
                hop.to = end_of(&d.end);
                units.push(Unit::Chain {
                    start: end_of(&d.start),
                    hops: vec![hop],
                });
            } else {
                units.push(Unit::Chain {
                    start: end_of(&written[i].left),
                    hops: written[i..=j]
                        .iter()
                        .map(|d| {
                            let mut hop = d.written.clone();
                            hop.to = end_of(&d.right);
                            hop
                        })
                        .collect(),
                });
            }
            i = j + 1;
        }
        Document {
            units,
            ..Document::default()
        }
    }

    fn locations(&self, nodes: &BTreeMap<Key, bool>, rels: &BTreeSet<Key>) -> Vec<Location> {
        let node_places = nodes.keys().flat_map(|k| {
            let defs = self.definitions(k);
            defs.iter().map(move |d| (d.at, k))
        });
        let rel_places = rels
            .iter()
            .flat_map(|k| self.rels[k].defs.iter().map(move |d| (d.at, k)));
        let mut places: Vec<_> = node_places.chain(rel_places).collect();
        places.sort();
        places
            .into_iter()
            .map(|(at, key)| Location {
                input: at.input,
                line: at.line,
                column: at.column,
                id: key.id().map(str::to_string),
            })
            .collect()
    }
}

/// Search `inputs`, read as one graph (ADR-026 sections 2.3 to 2.6). Layout rules are not applied:
/// a directory is its partition files, given as inputs.
pub fn search(inputs: &[Input], settings: &LoadSettings, query: &Query) -> Result<Found, String> {
    let mut graph = Graph::default();
    let mut again: Vec<SetDiagnostic> = Vec::new();
    let report =
        strict::check_set_with(
            inputs,
            settings,
            &SetOptions::default(),
            &[],
            None,
            &mut |i, low| {
                let mut s = settings.clone();
                s.file_name = Some(inputs[i].name.to_string());
                again.extend(graph.add(i, inputs[i].bytes, low, &s).into_iter().map(
                    |diagnostic| SetDiagnostic {
                        input: i,
                        diagnostic,
                    },
                ));
            },
        )?;
    let mut diagnostics = report.diagnostics;
    diagnostics.extend(again);
    // What only a load cannot keep is no problem of a search.
    diagnostics.retain(|d| d.diagnostic.code != code::FILE_RECORD_NOT_STORED);
    diagnostics.sort_by_key(|d| (d.input, d.diagnostic.span.map_or(usize::MAX, |s| s.start)));

    let (nodes, rels) = graph.select(query);
    let form = query.format.map_or(OutputForm::Lines, OutputForm::from);
    let text = canonical::write(&graph.document(&nodes, &rels, query.empty_ends), form);
    Ok(Found {
        diagnostics,
        count: nodes.len() + rels.len(),
        locations: graph.locations(&nodes, &rels),
        text,
    })
}

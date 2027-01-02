//! The inputs of `match` as definitions of elements (ADR-026 sections 2.5 and 2.6).

use crate::canonical::{self, End, Hop, Node, Pos, Unit};
use crate::diagnostics::{code, Diagnostic, LineIndex};
use crate::profile::{self, LoadPlan, Source};
use crate::settings::LoadSettings;
use gram_frame::{lower, Code as FrameCode, Lowering, Spelling};
use gram_value::Value;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::ops::Range;

/// An element of the graph: an identifier, or for an anonymous one where it is written.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) enum Key {
    Id(String),
    Anon(usize, usize),
}

impl Key {
    pub fn id(&self) -> Option<&str> {
        match self {
            Key::Id(id) => Some(id),
            Key::Anon(..) => None,
        }
    }
}

/// Where a definition is written: the input, and the line and column of its first byte.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct At {
    pub input: usize,
    pub byte: usize,
    pub line: usize,
    pub column: usize,
}

pub(crate) struct NodeDef {
    pub at: At,
    pub labels: Vec<String>,
    pub props: Vec<(String, Value)>,
    /// As the writer holds it.
    pub written: Node,
}

pub(crate) struct RelDef {
    pub at: At,
    pub ty: Option<String>,
    pub props: Vec<(String, Value)>,
    pub start: Key,
    pub end: Key,
    pub written: Hop,
    /// The statement it is written in and its place there, and the keys of its left and right ends.
    pub chain: usize,
    pub hop: usize,
    pub left: Key,
    pub right: Key,
}

#[derive(Default)]
pub(crate) struct Rel {
    pub defs: Vec<RelDef>,
    /// A relationship that nothing defines, as it is referenced.
    pub reference: Option<Box<RelDef>>,
}

impl Rel {
    /// The definitions, or the reference when there is none.
    pub fn written(&self) -> impl Iterator<Item = &RelDef> {
        let reference = self.reference.as_deref().filter(|_| self.defs.is_empty());
        self.defs.iter().chain(reference)
    }
}

#[derive(Default)]
pub(crate) struct Graph {
    pub nodes: BTreeMap<Key, Vec<NodeDef>>,
    pub rels: BTreeMap<Key, Rel>,
    chains: usize,
}

/// The errors of a file that is searched all the same (ADR-026 section 2.5). A kind conflict is not
/// one of them here: this is a file read on its own.
const SEARCHED: [&str; 5] = [
    code::ID_UNDEFINED_REFERENCE,
    code::ID_REL_NEVER_DEFINED,
    code::ID_DUPLICATE_DEFINITION,
    code::ID_ENDPOINTS_DIFFER,
    code::FILE_DUPLICATE_RECORD,
];

fn unsearchable(d: &Diagnostic) -> bool {
    d.is_error() && !SEARCHED.contains(&d.code)
}

fn plan_of(text: &str, low: &Lowering, settings: &LoadSettings) -> LoadPlan {
    let body = text.strip_prefix('\u{feff}').unwrap_or(text);
    let base = text.len() - body.len();
    let index = LineIndex::new(body.as_bytes(), base);
    let src = Source {
        text,
        index: &index,
        base,
    };
    profile::build(low, &src, settings)
}

/// The identifier spans of the elements `gram-frame` dropped.
fn dropped(low: &Lowering) -> Vec<Range<usize>> {
    low.diagnostics
        .iter()
        .filter(|d| {
            matches!(
                d.code,
                FrameCode::DuplicateDefinition | FrameCode::EndpointConflict
            )
        })
        .filter_map(|d| d.focus_span.clone())
        .collect()
}

/// The identifier a written identifier stands for.
fn identifier_of(written: &str) -> Option<String> {
    lower(&format!("({written})"))
        .frame
        .rows()
        .iter()
        .find_map(|r| r.id.clone())
}

/// A file read so that nothing of it is dropped: `text` with the identifiers of dropped elements
/// blanked, and those identifiers by where they were.
struct Whole {
    text: String,
    low: Lowering,
    blanked: Vec<(Range<usize>, String)>,
}

/// Blank each identifier that `gram-frame` reports for a dropped element and read again, until it
/// drops none. A dropped element takes the relationships written on it with it, silently, so the
/// span of the dropped element alone is not enough (ADR-026 section 2.6).
fn read_whole(text: &str) -> Option<Whole> {
    let mut whole = Whole {
        text: text.to_string(),
        low: lower(text),
        blanked: Vec::new(),
    };
    loop {
        let spans = dropped(&whole.low);
        if spans.is_empty() {
            return Some(whole);
        }
        let mut bytes = whole.text.into_bytes();
        let mut progress = false;
        for span in spans {
            let written = std::str::from_utf8(&bytes[span.clone()]).ok()?.to_string();
            let Some(id) = identifier_of(&written) else {
                continue;
            };
            bytes[span.clone()].fill(b' ');
            whole.blanked.push((span, id));
            progress = true;
        }
        if !progress {
            return None;
        }
        whole.text = String::from_utf8(bytes).ok()?;
        whole.low = lower(&whole.text);
    }
}

impl Graph {
    /// Add the definitions of one input, read as `low`. Returns the diagnostics that only this
    /// second reading found; with an error among them, or one of the file as written that is not
    /// searched, nothing of the file is added.
    pub fn add(
        &mut self,
        input: usize,
        bytes: &[u8],
        low: &Lowering,
        settings: &LoadSettings,
    ) -> Vec<Diagnostic> {
        let Ok(text) = std::str::from_utf8(bytes) else {
            return Vec::new();
        };
        let first = plan_of(text, low, settings);
        if first.diagnostics.iter().any(unsearchable) {
            return Vec::new();
        }
        let again;
        let (text, low, blanked): (&str, &Lowering, &[(Range<usize>, String)]) =
            if dropped(low).is_empty() {
                (text, low, &[])
            } else {
                let Some(whole) = read_whole(text) else {
                    return Vec::new();
                };
                again = whole;
                (&again.text, &again.low, &again.blanked)
            };

        // The identifiers to give back: to a node by its start, to a relationship by its arrow.
        let blank_in = |r: &Range<usize>| {
            blanked
                .iter()
                .find(|(b, _)| r.start <= b.start && b.end <= r.end)
                .map(|(_, id)| id.clone())
        };
        let mut node_ids: HashMap<usize, String> = HashMap::new();
        let mut rel_ids: HashMap<usize, String> = HashMap::new();
        let mut arrow_of_row: HashMap<(usize, usize), usize> = HashMap::new();
        // Restatements that only blanking left untyped.
        let mut bare_arrows: Vec<usize> = Vec::new();
        for (row, prov) in low.frame.rows().iter().zip(low.provenance.rows()).skip(1) {
            match prov.spelling {
                Spelling::Node | Spelling::BareReference => {
                    if let Some(id) = blank_in(&prov.span) {
                        node_ids.insert(prov.span.start, id);
                    }
                }
                Spelling::Arrow => {
                    let Some(arrow) = &prov.arrow else { continue };
                    arrow_of_row.insert((prov.span.start, prov.span.end), arrow.span.start);
                    if let Some(id) = arrow.brackets.as_ref().and_then(blank_in) {
                        rel_ids.insert(arrow.span.start, id);
                        if row.labels.is_empty() && row.props.is_empty() {
                            bare_arrows.push(arrow.span.start);
                        }
                    }
                }
                _ => {}
            }
        }

        // The first plan is the plan of a file that drops nothing.
        let plan = if blanked.is_empty() {
            first
        } else {
            plan_of(text, low, settings)
        };
        let found: Vec<Diagnostic> = plan
            .diagnostics
            .iter()
            .filter(|d| unsearchable(d))
            .filter(|d| {
                let bare = d.span.is_some_and(|s| bare_arrows.contains(&s.start));
                !(d.code == code::REL_NO_TYPE && bare)
            })
            .cloned()
            .collect();
        if !found.is_empty() {
            return found;
        }
        // One identifier as both kinds within a file, which the reader may report only as a
        // second definition (ADR-026 section 2.5).
        let node_keys: Vec<Option<String>> = plan
            .nodes
            .iter()
            .map(|n| {
                node_ids
                    .get(&n.span.start)
                    .cloned()
                    .or_else(|| n.key.clone())
            })
            .collect();
        let named: HashSet<&String> = node_keys.iter().flatten().collect();
        let both = plan.rels.iter().find_map(|r| {
            let id = rel_ids.get(&r.span.start).or(r.key.as_ref())?;
            named.contains(id).then(|| (id.clone(), r.span))
        });
        if let Some((id, span)) = both {
            return vec![Diagnostic::error(
                code::ID_KIND_CONFLICT,
                span,
                format!(
                    "`{id}` is both a node and a relationship in this file, which is therefore not \
                     searched"
                ),
            )];
        }
        let Ok(doc) = canonical::from_lowering(text, low) else {
            return Vec::new();
        };

        let body = text.strip_prefix('\u{feff}').unwrap_or(text);
        let base = text.len() - body.len();
        let index = LineIndex::new(body.as_bytes(), base);
        let at = |byte: usize| {
            // The first byte of the pattern itself.
            let byte = byte + text[byte..].len() - text[byte..].trim_start().len();
            let span = index.span(byte - base, byte - base);
            At {
                input,
                byte,
                line: span.line,
                column: span.column,
            }
        };

        // The elements as the writer holds them, by where they are written.
        let mut nodes: HashMap<usize, &Node> = HashMap::new();
        let mut hops: HashMap<usize, (usize, usize, &Hop)> = HashMap::new();
        for (c, unit) in doc.units.iter().enumerate() {
            let keep = |n: &'_ Node| n.pos.0.map(|p| p.0);
            match unit {
                Unit::Node(n) => {
                    if let Some(start) = keep(n) {
                        nodes.insert(start, n);
                    }
                }
                Unit::Chain { start, hops: chain } => {
                    let mut left = start;
                    for (h, hop) in chain.iter().enumerate() {
                        for end in [left, &hop.to] {
                            if let End::Anon(n) = end {
                                if let Some(start) = keep(n) {
                                    nodes.insert(start, n);
                                }
                            }
                        }
                        let arrow = hop.pos.0.and_then(|p| arrow_of_row.get(&p).copied());
                        if let Some(arrow) = arrow {
                            hops.insert(arrow, (self.chains + c, h, hop));
                        }
                        left = &hop.to;
                    }
                }
            }
        }
        self.chains += doc.units.len();

        let mut keys: Vec<Key> = Vec::with_capacity(plan.nodes.len());
        for n in &plan.nodes {
            let start = n.span.start;
            let id = node_ids.get(&start).cloned().or_else(|| n.key.clone());
            let key = match &id {
                Some(id) => Key::Id(id.clone()),
                None => Key::Anon(input, start),
            };
            keys.push(key.clone());
            let defs = self.nodes.entry(key).or_default();
            // An anonymous node is an element even when nothing is written in it.
            if !n.defined && id.is_some() {
                continue;
            }
            let Some(written) = nodes.get(&start) else {
                continue;
            };
            let mut written = (*written).clone();
            written.id = id;
            defs.push(NodeDef {
                at: at(start),
                labels: n.labels.clone(),
                props: n
                    .props
                    .iter()
                    .map(|(k, v)| (k.clone(), v.value.clone()))
                    .collect(),
                written,
            });
        }

        // An end of a relationship in the writer's terms: its node's position, or its identifier.
        for r in &plan.rels {
            let arrow = r.span.start;
            let Some(&(chain, hop, written)) = hops.get(&arrow) else {
                continue;
            };
            let (Some(start), Some(end)) = (keys.get(r.start), keys.get(r.end)) else {
                continue;
            };
            let id = rel_ids.get(&arrow).cloned().or_else(|| r.key.clone());
            let key = match &id {
                Some(id) => Key::Id(id.clone()),
                None => Key::Anon(input, arrow),
            };
            // The writer turns a hop on its own to point right; in a longer statement it keeps
            // the direction it was written in.
            let (left_key, right_key) = if written.backward {
                (end.clone(), start.clone())
            } else {
                (start.clone(), end.clone())
            };
            let mut written = written.clone();
            written.id = id;
            written.pos = Pos(None);
            let def = RelDef {
                at: at(arrow),
                ty: r.rel_type.clone(),
                props: r
                    .props
                    .iter()
                    .map(|(k, v)| (k.clone(), v.value.clone()))
                    .collect(),
                start: start.clone(),
                end: end.clone(),
                written,
                chain,
                hop,
                left: left_key,
                right: right_key,
            };
            let rel = self.rels.entry(key).or_default();
            if r.defined {
                rel.defs.push(def);
            } else if rel.reference.is_none() {
                rel.reference = Some(Box::new(def));
            }
        }
        Vec::new()
    }
}

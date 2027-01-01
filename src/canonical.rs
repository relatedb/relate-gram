//! The canonical text of a graph kept in a file (ADR-021).
//!
//! One definition of the form. The writer takes parsed elements (`Element`), whatever produced
//! them: the exporter builds them from a database (`export.rs`), and [`from_source`] builds them from a
//! file's own gram-frame lowering with no database (ADR-021 section 2.4). The same text comes out
//! either way, and writing it a second time gives the same bytes.

use crate::comments::{self, Notes, Target};
use crate::diagnostics::{code, Diagnostic, LineIndex};
use crate::names;
use crate::profile::has_record;
use gram_frame::{lower, Code as FrameCode, Direction, Handle, Spelling};
use gram_value::Value;
use std::collections::{HashMap, HashSet};
use std::ops::Range;

/// What a caller asks for (ADR-021 section 2.6).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum OutputForm {
    /// The interchange form of ADR-002: one element per line, in the order of Relate's ids.
    #[default]
    Interchange,
    /// `multiline`: each property on its own line, in identifier order (ADR-021 sections 2.1 to 2.3).
    Multiline,
    /// `lines`: the same elements in the same order, one per line, no blank line.
    Lines,
}

/// A text format that a file can be checked against and rewritten in (`--format`). The
/// interchange form is not one: it keeps Relate's order, which a file cannot be held to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextFormat {
    /// Each property on its own line ([`OutputForm::Multiline`]).
    Multiline,
    /// One element per line ([`OutputForm::Lines`]).
    Lines,
}

impl TextFormat {
    /// The format a `--format` name selects.
    pub fn from_name(name: &str) -> Option<TextFormat> {
        match name {
            "multiline" => Some(TextFormat::Multiline),
            "lines" => Some(TextFormat::Lines),
            _ => None,
        }
    }

    fn name(self) -> &'static str {
        match self {
            TextFormat::Multiline => "multiline",
            TextFormat::Lines => "lines",
        }
    }
}

impl From<TextFormat> for OutputForm {
    fn from(format: TextFormat) -> OutputForm {
        match format {
            TextFormat::Multiline => OutputForm::Multiline,
            TextFormat::Lines => OutputForm::Lines,
        }
    }
}

/// One property as written: the key, the text of its value, and whether it is an embedding.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Prop {
    pub key: String,
    pub text: String,
    pub embedding: bool,
    pub notes: Notes,
}

/// Where an element was written in its source text: byte offsets of its pattern. Two positions are
/// always equal, so that a graph compares by what it holds and not by where it was written.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Pos(pub Option<(usize, usize)>);

impl PartialEq for Pos {
    fn eq(&self, _: &Pos) -> bool {
        true
    }
}
impl Eq for Pos {}

/// One end of a relationship.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum End {
    Id(String),
    /// A node with no identifier, written where it stands.
    Anon(Node),
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub(crate) struct Node {
    pub id: Option<String>,
    pub labels: Vec<String>,
    pub props: Vec<Prop>,
    pub defined: bool,
    pub pos: Pos,
    pub notes: Notes,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Hop {
    pub id: Option<String>,
    /// `None` when the arrow only restates a relationship defined elsewhere.
    pub ty: Option<String>,
    pub props: Vec<Prop>,
    /// A hop of a chain written with a left arrow keeps it; otherwise the arrow points right.
    pub backward: bool,
    pub to: End,
    pub pos: Pos,
    pub notes: Notes,
}

/// One thing written as a statement.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Unit {
    Node(Node),
    /// A start and one or more hops. A chain has more than one hop only where the hops share an
    /// anonymous node, which no second statement could refer to.
    Chain {
        start: End,
        hops: Vec<Hop>,
    },
}

/// A file's elements: an optional record and the units.
#[derive(Clone, Debug, Default)]
pub(crate) struct Document {
    /// The top-level record's properties, `None` when the file has none.
    pub record: Option<Vec<Prop>>,
    pub units: Vec<Unit>,
    /// The comments of the header record itself; those of a key are on its property.
    pub record_notes: Notes,
    /// The comments after the last element.
    pub tail: Notes,
}

fn ordered(props: &[Prop]) -> Vec<&Prop> {
    let mut v: Vec<&Prop> = props.iter().collect();
    v.sort_by(|a, b| (a.embedding, a.key.as_bytes()).cmp(&(b.embedding, b.key.as_bytes())));
    v
}

/// How an element is written.
#[derive(Clone, Copy)]
struct Style {
    multi: bool,
    /// Write the comments of properties; the text that orders elements leaves them out.
    notes: bool,
}

/// `head`, the properties in `{ }`, `tail`. Multi-line puts one property on each line.
fn block(head: &str, props: &[&Prop], tail: &str, style: Style) -> String {
    if props.is_empty() {
        return format!("{head}{tail}");
    }
    let item = |p: &Prop| format!("{}: {}", names::name(&p.key), p.text);
    if style.multi {
        let mut out = format!("{head} {{\n");
        for p in props {
            if style.notes {
                for note in &p.notes.0 {
                    out.push_str("  ");
                    out.push_str(note);
                    out.push('\n');
                }
            }
            out.push_str("  ");
            out.push_str(&item(p));
            out.push_str(",\n");
        }
        out.push('}');
        out.push_str(tail);
        out
    } else {
        let list: Vec<String> = props.iter().map(|p| item(p)).collect();
        format!("{head} {{{}}}{tail}", list.join(", "))
    }
}

fn sorted_labels(labels: &[String]) -> Vec<&String> {
    let mut v: Vec<&String> = labels.iter().collect();
    v.sort_by(|a, b| a.as_bytes().cmp(b.as_bytes()));
    v
}

fn node_text(n: &Node, style: Style) -> String {
    let mut head = String::from("(");
    if let Some(id) = &n.id {
        head.push_str(&names::identifier(id));
    }
    for l in sorted_labels(&n.labels) {
        head.push(':');
        head.push_str(&names::name(l));
    }
    let props = ordered(&n.props);
    if props.is_empty() && n.labels.is_empty() && n.defined && n.id.is_some() {
        return format!("{head} {{}})");
    }
    block(&head, &props, ")", style)
}

fn end_text(e: &End, style: Style) -> String {
    match e {
        End::Id(id) => format!("({})", names::identifier(id)),
        End::Anon(n) => node_text(n, style),
    }
}

fn hop_text(h: &Hop, style: Style) -> String {
    let mut head = String::from("[");
    if let Some(id) = &h.id {
        head.push_str(&names::identifier(id));
    }
    if let Some(ty) = &h.ty {
        head.push(':');
        head.push_str(&names::name(ty));
    }
    let props = ordered(&h.props);
    let body = block(&head, &props, "]", style);
    if h.backward {
        format!("<-{body}-")
    } else {
        format!("-{body}->")
    }
}

fn unit_text(u: &Unit, style: Style) -> String {
    match u {
        Unit::Node(n) => node_text(n, style),
        Unit::Chain { start, hops } => {
            let mut out = end_text(start, style);
            for h in hops {
                out.push_str(&hop_text(h, style));
                out.push_str(&end_text(&h.to, style));
            }
            out
        }
    }
}

/// The identifier a unit is ordered by, and whether it is a definition (ADR-021 section 2.2).
pub(crate) fn identity(u: &Unit) -> Option<(&str, bool)> {
    match u {
        Unit::Node(n) => n.id.as_deref().map(|id| (id, n.defined)),
        Unit::Chain { hops, .. } if hops.len() == 1 => {
            let h = &hops[0];
            h.id.as_deref()
                .map(|id| (id, h.ty.is_some() || !h.props.is_empty()))
        }
        Unit::Chain { .. } => None,
    }
}

/// The units in the order of ADR-021 section 2.2, each with its multi-line text.
type Keyed<'a> = (Option<(&'a str, bool)>, String, &'a Unit);

pub(crate) fn sorted_indices(units: &[Unit]) -> Vec<usize> {
    let mut keyed: Vec<(usize, Keyed)> = units
        .iter()
        .enumerate()
        .map(|(i, u)| {
            let id = identity(u);
            let text = if id.is_none() {
                unit_text(
                    u,
                    Style {
                        multi: true,
                        notes: false,
                    },
                )
            } else {
                String::new()
            };
            (i, (id, text, u))
        })
        .collect();
    keyed.sort_by(|(_, a), (_, b)| match (&a.0, &b.0) {
        (Some((x, dx)), Some((y, dy))) => (x.as_bytes(), !dx).cmp(&(y.as_bytes(), !dy)),
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (None, None) => a.1.as_bytes().cmp(b.1.as_bytes()),
    });
    keyed.into_iter().map(|(i, _)| i).collect()
}

fn sorted_units(units: &[Unit]) -> Vec<&Unit> {
    sorted_indices(units)
        .into_iter()
        .map(|i| &units[i])
        .collect()
}

fn record_order(props: &[Prop]) -> Vec<&Prop> {
    // `kind` first, the others in byte order (ADR-021 section 2.2).
    let mut v: Vec<&Prop> = props.iter().collect();
    v.sort_by(|a, b| (a.key != "kind", a.key.as_bytes()).cmp(&(b.key != "kind", b.key.as_bytes())));
    v
}

fn record_text(props: &[Prop], style: Style) -> String {
    let v = record_order(props);
    if v.is_empty() {
        return "{}".to_string();
    }
    let text = block("", &v, "", style);
    text.trim_start().to_string()
}

fn lines_of<'a>(notes: impl IntoIterator<Item = &'a String>) -> String {
    notes.into_iter().map(|n| format!("{n}\n")).collect()
}

/// The comments written above an element: its own, and where it is on one line, those of its
/// properties.
fn above<'a>(notes: &'a Notes, props: Vec<&'a Prop>, multi: bool, out: &mut Vec<&'a String>) {
    out.extend(&notes.0);
    if !multi {
        out.extend(props.into_iter().flat_map(|p| &p.notes.0));
    }
}

fn unit_notes(u: &Unit, multi: bool) -> String {
    let mut out: Vec<&String> = Vec::new();
    match u {
        Unit::Node(n) => above(&n.notes, ordered(&n.props), multi, &mut out),
        Unit::Chain { start, hops } => {
            if let End::Anon(n) = start {
                above(&n.notes, ordered(&n.props), multi, &mut out);
            }
            for h in hops {
                above(&h.notes, ordered(&h.props), multi, &mut out);
                if let End::Anon(n) = &h.to {
                    above(&n.notes, ordered(&n.props), multi, &mut out);
                }
            }
        }
    }
    lines_of(out)
}

/// The text of a file in the given form.
pub(crate) fn write(doc: &Document, form: OutputForm) -> String {
    let multi = form == OutputForm::Multiline;
    let style = Style { multi, notes: true };
    let sep = if multi { "\n\n" } else { "\n" };
    let mut parts: Vec<String> = Vec::new();
    // With no header record to sit above, its comments lead the first element.
    let mut lead = lines_of(&doc.record_notes.0);
    if let Some(r) = &doc.record {
        let mut notes: Vec<&String> = Vec::new();
        above(&doc.record_notes, record_order(r), multi, &mut notes);
        parts.push(lines_of(notes) + &record_text(r, style));
        lead.clear();
    }
    for u in sorted_units(&doc.units) {
        parts.push(std::mem::take(&mut lead) + &unit_notes(u, multi) + &unit_text(u, style));
    }
    let mut tail = lead + &lines_of(&doc.tail.0);
    if tail.ends_with('\n') {
        tail.pop();
        parts.push(tail);
    }
    if parts.is_empty() {
        return String::new();
    }
    let mut out = parts.join(sep);
    out.push('\n');
    out
}

// ---- the file side ----------------------------------------------------------------------------

pub(crate) fn prop_of(key: &str, v: &Value) -> Result<Prop, String> {
    let text = v.to_text().map_err(|ds| {
        ds.into_iter()
            .map(|d| d.message)
            .collect::<Vec<_>>()
            .join("; ")
    })?;
    let embedding = matches!(v, Value::Tagged(t) if t.tag() == "embedding");
    Ok(Prop {
        key: key.to_string(),
        text,
        embedding,
        notes: Notes::default(),
    })
}

fn props_of(map: &gram_value::Map) -> Result<Vec<Prop>, String> {
    map.iter().map(|(k, v)| prop_of(k, v)).collect()
}

fn inside(spans: &[Range<usize>], at: &Range<usize>) -> bool {
    let i = spans.partition_point(|s| s.start <= at.start);
    spans[i.saturating_sub(2)..i]
        .iter()
        .any(|s| s.start <= at.start && at.end <= s.end)
}

/// A file's elements from its own parse, with no database (ADR-021 section 2.4). `Err` is the
/// reason the file has no canonical text: a construct the form does not cover.
pub(crate) fn from_source(text: &str) -> Result<Document, String> {
    from_lowering(text, &lower(text))
}

/// As [`from_source`], from a lowering already made of `text`.
pub(crate) fn from_lowering(text: &str, low: &gram_frame::Lowering) -> Result<Document, String> {
    if low
        .diagnostics
        .iter()
        .any(|d| matches!(d.code, FrameCode::SyntaxError | FrameCode::MissingToken))
    {
        return Err("the file has a syntax error".to_string());
    }
    let rows = low.frame.rows();
    let prov = low.provenance.rows();
    let n = rows.len();
    let mut doc = Document::default();
    if prov[0].record_span.is_some() || !rows[0].props.is_empty() {
        doc.record = Some(props_of(&rows[0].props)?);
    }

    // The spans of the hops: a node inside one is an end of it, not a statement.
    let mut hop_rows: Vec<usize> = (1..n)
        .filter(|&h| prov[h].spelling == Spelling::Arrow)
        .collect();
    hop_rows.sort_by_key(|&h| prov[h].span.start);
    let hop_spans: Vec<Range<usize>> = hop_rows.iter().map(|&h| prov[h].span.clone()).collect();

    if prov[1..].iter().any(|p| {
        matches!(
            p.spelling,
            Spelling::Bracket | Spelling::AnnotationShorthand
        )
    }) {
        return Err(
            "a bracket pattern or an annotation cannot be written in this format".to_string(),
        );
    }

    let node_of = |h: usize| -> Result<Node, String> {
        let row = &rows[h];
        let defined = prov[h].spelling != Spelling::BareReference
            && (!row.labels.is_empty() || !row.props.is_empty() || {
                let from = prov[h]
                    .id_span
                    .as_ref()
                    .map_or(prov[h].span.start + 1, |s| s.end);
                has_record(text, from, prov[h].span.end.saturating_sub(1))
            });
        Ok(Node {
            id: row.id.clone(),
            labels: row.labels.clone(),
            props: props_of(&row.props)?,
            defined,
            pos: Pos(Some((prov[h].span.start, prov[h].span.end))),
            notes: Notes::default(),
        })
    };
    let end_of = |m: Handle| -> Result<End, String> {
        let m = m as usize;
        match &rows[m].id {
            Some(id) => Ok(End::Id(id.clone())),
            None => Ok(End::Anon(node_of(m)?)),
        }
    };

    // Statements that are nodes.
    #[allow(clippy::needless_range_loop)]
    for h in 1..n {
        if !matches!(prov[h].spelling, Spelling::Node | Spelling::BareReference) {
            continue;
        }
        let node = node_of(h)?;
        let standalone = |sp: &Range<usize>| !inside(&hop_spans, sp);
        let emit = match (&node.id, node.defined) {
            (Some(_), true) => true,
            (Some(_), false) => {
                prov[h].mentions.iter().any(standalone)
                    || (prov[h].mentions.is_empty() && standalone(&prov[h].span))
            }
            (None, _) => standalone(&prov[h].span),
        };
        if emit {
            doc.units.push(Unit::Node(node));
        }
    }

    // Hops, joined where they share an anonymous node.
    struct H {
        left: usize,
        right: usize,
        source: Handle,
        target: Handle,
        hop: Hop,
        left_end: End,
    }
    let mut hops: Vec<H> = Vec::new();
    for &h in &hop_rows {
        let row = &rows[h];
        let (Some(&s), Some(&t)) = (row.members.first(), row.members.get(1)) else {
            continue;
        };
        let backward = prov[h]
            .arrow
            .as_ref()
            .is_some_and(|a| a.direction == Direction::Backward);
        let (left, right) = if backward { (t, s) } else { (s, t) };
        hops.push(H {
            left: left as usize,
            right: right as usize,
            source: s,
            target: t,
            left_end: end_of(left)?,
            hop: Hop {
                id: row.id.clone(),
                ty: row.labels.first().cloned(),
                props: props_of(&row.props)?,
                backward,
                to: end_of(right)?,
                pos: Pos(Some((prov[h].span.start, prov[h].span.end))),
                notes: Notes::default(),
            },
        });
    }
    let mut i = 0;
    while i < hops.len() {
        let mut j = i;
        while j + 1 < hops.len()
            && rows[hops[j].right].id.is_none()
            && hops[j].right == hops[j + 1].left
        {
            j += 1;
        }
        if i == j {
            // One hop is written `(source)-[...]->(target)`, whichever way it was written.
            let mut hop = hops[i].hop.clone();
            hop.backward = false;
            hop.to = end_of(hops[i].target)?;
            doc.units.push(Unit::Chain {
                start: end_of(hops[i].source)?,
                hops: vec![hop],
            });
        } else {
            doc.units.push(Unit::Chain {
                start: hops[i].left_end.clone(),
                hops: hops[i..=j].iter().map(|h| h.hop.clone()).collect(),
            });
        }
        i = j + 1;
    }
    let mentions: Vec<(usize, &str)> = (1..n)
        .filter_map(|h| rows[h].id.as_deref().map(|id| (h, id)))
        .flat_map(|(h, id)| prov[h].mentions.iter().map(move |m| (m.start, id)))
        .collect();
    let ids: Vec<Option<&str>> = rows.iter().map(|r| r.id.as_deref()).collect();
    let scan = comments::scan(text, &low.provenance);
    attach(&mut doc, scan, &mentions, &ids);
    Ok(doc)
}

/// The comments of one pattern.
#[derive(Default)]
struct Bag {
    element: Vec<String>,
    props: HashMap<String, Vec<String>>,
}

impl Bag {
    fn give(&mut self, notes: &mut Notes, props: &mut [Prop]) {
        notes.0.append(&mut self.element);
        for p in props {
            if let Some(mut found) = self.props.remove(&p.key) {
                p.notes.0.append(&mut found);
            }
        }
        // A comment of a property the element does not have stays with the element.
        let mut rest: Vec<_> = self.props.drain().collect();
        rest.sort();
        notes.0.extend(rest.into_iter().flat_map(|r| r.1));
    }
}

fn each_node(u: &mut Unit, f: &mut dyn FnMut(&mut Node)) {
    match u {
        Unit::Node(n) => f(n),
        Unit::Chain { start, hops } => {
            if let End::Anon(n) = start {
                f(n);
            }
            for h in hops {
                if let End::Anon(n) = &mut h.to {
                    f(n);
                }
            }
        }
    }
}

/// Give each comment to the header record, an element or a property of `doc` (ADR-021 section
/// 2.7). `mentions` are the places an identifier appears.
fn attach(
    doc: &mut Document,
    scan: comments::Scan,
    mentions: &[(usize, &str)],
    ids: &[Option<&str>],
) {
    if scan.comments.is_empty() {
        return;
    }
    let patterns = &scan.patterns;
    // The patterns that have an element of their own, by where they start.
    let mut slots: HashSet<usize> = HashSet::new();
    let mut by_id: HashMap<String, usize> = HashMap::new();
    for u in &mut doc.units {
        each_node(u, &mut |n| {
            if let Some((start, _)) = n.pos.0 {
                slots.insert(start);
                if let Some(id) = &n.id {
                    by_id.insert(id.clone(), start);
                }
            }
        });
    }
    let arrow_of = |h: &Hop| -> Option<usize> {
        let (start, end) = h.pos.0?;
        let from = patterns.partition_point(|p| p.start <= start);
        patterns.get(from).map(|p| p.start).filter(|&s| s < end)
    };
    for u in &doc.units {
        if let Unit::Chain { hops, .. } = u {
            for h in hops {
                if let Some(at) = arrow_of(h) {
                    slots.insert(at);
                    if let Some(id) = &h.id {
                        by_id.insert(id.clone(), at);
                    }
                }
            }
        }
    }
    // The header record is the pattern that starts where no element does, at the front.
    let header = doc
        .record
        .is_some()
        .then(|| patterns.first().map(|p| p.start))
        .flatten()
        .filter(|s| !slots.contains(s));
    slots.extend(header);
    let mentioned: HashMap<usize, usize> = mentions
        .iter()
        .filter_map(|(at, id)| by_id.get(*id).map(|&slot| (*at, slot)))
        .collect();

    // The slot for pattern `i`: its own, or that of the relationship it writes again; else one of
    // its statement, looking forward first for a
    // comment before it and backward first for one after it; else the element it names.
    let slot = |i: usize, after: bool| -> Option<usize> {
        let p = patterns[i];
        if slots.contains(&p.start) {
            return Some(p.start);
        }
        let again = p.restates.and_then(|row| by_id.get(ids[row]?));
        if let Some(&at) = again {
            return Some(at);
        }
        let same = |q: &&comments::Pattern| q.statement == p.statement;
        let forward = || patterns[i + 1..].iter().take_while(same);
        let backward = || patterns[..i].iter().rev().take_while(same);
        let own = |q: &comments::Pattern| slots.contains(&q.start).then_some(q.start);
        let found = if after {
            backward().find_map(own).or_else(|| forward().find_map(own))
        } else {
            forward().find_map(own).or_else(|| backward().find_map(own))
        };
        found.or_else(|| mentioned.get(&p.start).copied())
    };

    let mut bags: HashMap<usize, Bag> = HashMap::new();
    let mut tail = Vec::new();
    for (target, note) in scan.comments {
        let (at, key) = match target {
            Target::Element(i) => (slot(i, false), None),
            Target::Before(i) => (slot(i, false), None),
            Target::After(i) => (slot(i, true), None),
            Target::Property(i, key) => {
                let own = slots.contains(&patterns[i].start);
                (slot(i, false), own.then_some(key))
            }
            Target::Tail => (None, None),
        };
        match at {
            None => tail.push(note),
            Some(at) => {
                let bag = bags.entry(at).or_default();
                match key {
                    Some(key) => bag.props.entry(key).or_default().push(note),
                    None => bag.element.push(note),
                }
            }
        }
    }
    doc.tail.0 = tail;
    if let (Some(at), Some(record)) = (header, doc.record.as_mut()) {
        if let Some(mut bag) = bags.remove(&at) {
            bag.give(&mut doc.record_notes, record);
        }
    }
    for u in &mut doc.units {
        each_node(u, &mut |n| {
            if let Some(mut bag) = n.pos.0.and_then(|p| bags.remove(&p.0)) {
                bag.give(&mut n.notes, &mut n.props);
            }
        });
        if let Unit::Chain { hops, .. } = u {
            for h in hops {
                if let Some(mut bag) = arrow_of(h).and_then(|at| bags.remove(&at)) {
                    bag.give(&mut h.notes, &mut h.props);
                }
            }
        }
    }
}

/// The canonical text (or the stream) of `source` from its own parse, or why it has none.
pub fn text_of(source: &str, form: OutputForm) -> Result<String, String> {
    Ok(write(&from_source(source)?, form))
}

/// Where a file differs from its canonical text: the 1-based line, and the line expected.
fn first_difference(found: &str, expected: &str) -> Option<(usize, String, String)> {
    let mut f = found.split('\n');
    let mut e = expected.split('\n');
    let mut line = 0;
    loop {
        line += 1;
        match (f.next(), e.next()) {
            (None, None) => return None,
            (a, b) if a == b => continue,
            (a, b) => {
                return Some((
                    line,
                    a.unwrap_or("").to_string(),
                    b.unwrap_or("").to_string(),
                ))
            }
        }
    }
}

/// `format.drift` for a file that is not written in `form`; none for a file that is, and none for
/// a file that cannot be written in it (it reports its own errors).
pub fn drift(source: &[u8], format: TextFormat) -> Option<Diagnostic> {
    let text = std::str::from_utf8(source).ok()?;
    let expected = text_of(text, format.into()).ok()?;
    drift_from(source, text, &expected, format)
}

/// The drift of `source`, from a lowering already made of it.
pub(crate) fn drift_of(
    source: &[u8],
    low: &gram_frame::Lowering,
    format: TextFormat,
) -> Option<Diagnostic> {
    let text = std::str::from_utf8(source).ok()?;
    let expected = write(&from_lowering(text, low).ok()?, format.into());
    drift_from(source, text, &expected, format)
}

fn drift_from(source: &[u8], text: &str, expected: &str, format: TextFormat) -> Option<Diagnostic> {
    let (line, found, want) = first_difference(text, expected)?;
    let index = LineIndex::new(source, 0);
    let start: usize = text.split('\n').take(line - 1).map(|l| l.len() + 1).sum();
    let start = start.min(source.len());
    let end = (start + found.len()).min(source.len());
    let span = index.span(start, end);
    let shown = if want.is_empty() {
        "no line here".to_string()
    } else {
        format!("`{want}`")
    };
    Some(Diagnostic::error(
        code::FORMAT_DRIFT,
        span,
        format!(
            "the file is not in the {} format; line {line} should be {shown}",
            format.name()
        ),
    ))
}

/// The canonical text or the stream of `source` from its own parse, or the diagnostics that say
/// why there is none: a file with a syntax error reports it, and any other reason is
/// `construct.unsupported`.
pub fn normalize(source: &[u8], form: OutputForm) -> Result<String, Vec<Diagnostic>> {
    let text = match std::str::from_utf8(source) {
        Ok(t) => t,
        Err(_) => return Err(crate::check(source, &Default::default()).diagnostics),
    };
    text_of(text, form).map_err(|reason| {
        let errors: Vec<Diagnostic> = crate::check(source, &Default::default())
            .diagnostics
            .into_iter()
            .filter(Diagnostic::is_error)
            .collect();
        if errors.is_empty() {
            vec![Diagnostic::error_without_span(
                code::CONSTRUCT_UNSUPPORTED,
                reason,
            )]
        } else {
            errors
        }
    })
}

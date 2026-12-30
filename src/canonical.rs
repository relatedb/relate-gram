//! The canonical text of a graph kept in a file (ADR-021).
//!
//! One definition of the form. The writer takes parsed elements (`Element`), whatever produced
//! them: the exporter builds them from a database (`export.rs`), and [`from_source`] builds them from a
//! file's own gram-frame lowering with no database (ADR-021 section 2.4). The same text comes out
//! either way, and writing it a second time gives the same bytes.

use crate::diagnostics::{code, Diagnostic, LineIndex};
use crate::names;
use gram_frame::{lower, Code as FrameCode, Direction, Handle, Spelling};
use gram_value::Value;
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
}

fn ordered(props: &[Prop]) -> Vec<&Prop> {
    let mut v: Vec<&Prop> = props.iter().collect();
    v.sort_by(|a, b| (a.embedding, a.key.as_bytes()).cmp(&(b.embedding, b.key.as_bytes())));
    v
}

/// `head`, the properties in `{ }`, `tail`. Multi-line puts one property on each line.
fn block(head: &str, props: &[&Prop], tail: &str, multi: bool) -> String {
    if props.is_empty() {
        return format!("{head}{tail}");
    }
    let item = |p: &Prop| format!("{}: {}", names::name(&p.key), p.text);
    if multi {
        let mut out = format!("{head} {{\n");
        for p in props {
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

fn node_text(n: &Node, multi: bool) -> String {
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
    block(&head, &props, ")", multi)
}

fn end_text(e: &End, multi: bool) -> String {
    match e {
        End::Id(id) => format!("({})", names::identifier(id)),
        End::Anon(n) => node_text(n, multi),
    }
}

fn hop_text(h: &Hop, multi: bool) -> String {
    let mut head = String::from("[");
    if let Some(id) = &h.id {
        head.push_str(&names::identifier(id));
    }
    if let Some(ty) = &h.ty {
        head.push(':');
        head.push_str(&names::name(ty));
    }
    let props = ordered(&h.props);
    let body = block(&head, &props, "]", multi);
    if h.backward {
        format!("<-{body}-")
    } else {
        format!("-{body}->")
    }
}

fn unit_text(u: &Unit, multi: bool) -> String {
    match u {
        Unit::Node(n) => node_text(n, multi),
        Unit::Chain { start, hops } => {
            let mut out = end_text(start, multi);
            for h in hops {
                out.push_str(&hop_text(h, multi));
                out.push_str(&end_text(&h.to, multi));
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
                unit_text(u, true)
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

fn record_text(props: &[Prop], multi: bool) -> String {
    // `kind` first, the others in byte order (ADR-021 section 2.2).
    let mut v: Vec<&Prop> = props.iter().collect();
    v.sort_by(|a, b| (a.key != "kind", a.key.as_bytes()).cmp(&(b.key != "kind", b.key.as_bytes())));
    if v.is_empty() {
        return "{}".to_string();
    }
    let text = block("", &v, "", multi);
    text.trim_start().to_string()
}

/// The text of a file in the given form.
pub(crate) fn write(doc: &Document, form: OutputForm) -> String {
    let multi = form == OutputForm::Multiline;
    let sep = if multi { "\n\n" } else { "\n" };
    let mut parts: Vec<String> = Vec::new();
    if let Some(r) = &doc.record {
        parts.push(record_text(r, multi));
    }
    for u in sorted_units(&doc.units) {
        parts.push(unit_text(u, multi));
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

/// Whether the text between `from` and `to` holds a record (`{`), outside strings and comments.
fn has_record(text: &str, from: usize, to: usize) -> bool {
    text.get(from..to).is_some_and(|s| s.contains('{'))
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
    Ok(doc)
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

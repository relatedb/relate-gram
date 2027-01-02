//! The Relate profile: the pass over a `gram-frame` frame that applies Relate's rules and
//! builds the load plan (ADR-016 sections 2.1 and 2.2; ADR-001, ADR-003, ADR-006, ADR-008).
//!
//! gram-frame reads the text into a frame of elements with typed values, resolved identifiers,
//! diagnostics and provenance. This module classifies each element, applies the strictness rule
//! (reject anything that does not map directly to Cypher), reports relate-gram's own diagnostics
//! at the positions the collection fixes, and lists the nodes and relationships the loader writes.

use crate::diagnostics::{code, Diagnostic, LineIndex, Span};
use crate::settings::LoadSettings;
use crate::typed::Tag;
use gram_frame::{
    classify, ArrowFamily, Code as FrameCode, Direction, Frame, GraphClass, Handle, ItemProvenance,
    LabelSep, Lowering, PropProvenance, Row, RowProvenance, Spelling,
};
use gram_value::Value as GramValue;
use std::collections::HashMap;
use std::ops::Range;

/// The only file kind the loader supports (ADR-003 section 2.1).
const SUPPORTED_KIND: &str = "property-graph";

/// A property value the loader can store (ADR-013 section 2.1): a `gram_value::Value` of kind
/// integer, decimal, boolean, string, tagged (a recognized tag, ADR-012) or an array of one
/// kind, with where it was written.
#[derive(Clone, Debug, PartialEq)]
pub struct Lowered {
    pub value: GramValue,
    /// The position of the value.
    pub span: Span,
    /// The positions of an array's elements, in order; empty for any other value.
    pub items: Vec<Span>,
}

impl Lowered {
    fn scalar(value: GramValue, span: Span) -> Self {
        Lowered {
            value,
            span,
            items: Vec::new(),
        }
    }

    /// Whether the value is a typed value or an array of them. The loader writes these with
    /// constructor statements after the other properties (ADR-011 section 2.7).
    pub fn is_typed(&self) -> bool {
        match &self.value {
            GramValue::Tagged(_) => true,
            GramValue::Array(items) => matches!(items.first(), Some(GramValue::Tagged(_))),
            _ => false,
        }
    }
}

#[derive(Clone, Debug)]
pub struct PlannedNode {
    /// The identifier text, or `None` for an anonymous node.
    pub key: Option<String>,
    pub labels: Vec<String>,
    pub props: Vec<(String, Lowered)>,
    /// The definition's span, or the first reference's if it is never defined.
    pub span: Span,
    pub defined: bool,
}

impl PlannedNode {
    /// The warning for a node that is only referenced and never defined (ADR-001 section 2.3).
    pub fn reference_only_warning(&self) -> Option<Diagnostic> {
        match (&self.key, self.defined) {
            (Some(key), false) => Some(Diagnostic::warning(
                code::ID_REFERENCE_ONLY,
                self.span,
                format!("`{key}` is referenced but never defined; an empty node was created"),
            )),
            _ => None,
        }
    }
}

/// What an annotation relationship annotates (ADR-019 section 2.3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Annotates {
    /// A node: the relationship is a self-loop on it.
    Node,
    /// A relationship: the text of its identity, stored as `@of`.
    Relationship(String),
}

#[derive(Clone, Debug)]
pub struct PlannedRel {
    pub key: Option<String>,
    /// `None` until a definition supplies the type.
    pub rel_type: Option<String>,
    /// Indexes into `LoadPlan::nodes`.
    pub start: usize,
    pub end: usize,
    pub props: Vec<(String, Lowered)>,
    pub span: Span,
    pub defined: bool,
    /// Set for a relationship that stores an annotation (ADR-019 section 2.3).
    pub annotation: Option<Annotates>,
}

/// What matches an annotation that has no identity: its type, its endpoints and, for an
/// annotation of a relationship, the identity of its target (ADR-019 section 2.3).
pub type AnonymousKey = (String, usize, usize, Option<String>);

impl PlannedRel {
    /// The key of an annotation relationship; for other relationships, an empty-type key.
    pub fn anonymous_key(&self) -> AnonymousKey {
        let of = match &self.annotation {
            Some(Annotates::Relationship(t)) => Some(t.clone()),
            _ => None,
        };
        (
            self.rel_type.clone().unwrap_or_default(),
            self.start,
            self.end,
            of,
        )
    }
}

#[derive(Debug, Default)]
pub struct LoadPlan {
    pub nodes: Vec<PlannedNode>,
    pub rels: Vec<PlannedRel>,
    pub diagnostics: Vec<Diagnostic>,
}

impl LoadPlan {
    pub fn has_errors(&self) -> bool {
        self.diagnostics.iter().any(Diagnostic::is_error)
    }
}

/// The text of an identity value: a string as written, an integer in decimal.
/// Other values are not usable as an identity (ADR-001 section 2.1).
pub fn value_text(v: &Lowered) -> Option<String> {
    match &v.value {
        GramValue::String(s) => Some(s.clone()),
        GramValue::Integer(i) => Some(i.to_string()),
        _ => None,
    }
}

fn property_identity(props: &[(String, Lowered)], property: &str) -> Option<String> {
    props
        .iter()
        .find(|(k, _)| k == property)
        .and_then(|(_, v)| value_text(v))
}

/// The identity a node is matched by: its gram identifier, or the value of the
/// configured identity property (ADR-001 sections 2.7 and 2.10).
pub fn node_identity(n: &PlannedNode, settings: &LoadSettings) -> Option<String> {
    match &settings.node_id_property {
        None => n.key.clone(),
        Some(p) => property_identity(&n.props, p),
    }
}

pub fn rel_identity(r: &PlannedRel, settings: &LoadSettings) -> Option<String> {
    match &settings.relationship_id_property {
        None => r.key.clone(),
        Some(p) => property_identity(&r.props, p),
    }
}

/// The input of the profile: the text, and what maps a frame offset to a position.
pub(crate) struct Source<'a> {
    pub text: &'a str,
    pub index: &'a LineIndex,
    /// The length of a leading byte order mark: gram-frame's offsets count it, the index does not.
    pub base: usize,
}

impl Source<'_> {
    fn span(&self, r: &Range<usize>) -> Span {
        self.index.span(
            r.start.saturating_sub(self.base),
            r.end.saturating_sub(self.base),
        )
    }

    fn slice(&self, r: &Range<usize>) -> &str {
        &self.text[r.clone()]
    }
}

/// A construct outside the subset: where it is, and what to say.
struct Construct {
    range: Range<usize>,
    code: &'static str,
    message: &'static str,
}

/// Move `at` past whitespace and comments.
fn skip_trivia(text: &str, mut at: usize, end: usize) -> usize {
    let b = text.as_bytes();
    while at < end {
        if b[at].is_ascii_whitespace() {
            at += 1;
        } else if text[at..end].starts_with("//") {
            at += text[at..end].find('\n').map_or(end - at, |n| n + 1);
        } else if text[at..end].starts_with("/*") {
            at += text[at + 2..end].find("*/").map_or(end - at, |n| n + 4);
        } else {
            break;
        }
    }
    at
}

/// Whether the text of an element holds a record `{...}` after `from`, even an empty one. gram-frame
/// stores a row's properties, so `(a {})` and `(a)` give the same row; Relate treats the first as a
/// definition (ADR-001 section 2.3).
pub(crate) fn has_record(text: &str, from: usize, to: usize) -> bool {
    let at = skip_trivia(text, from.min(to), to);
    text[at..to].starts_with('{')
}

/// The `{` and `}` of the file's leading record, which gram-frame reads as row 0.
fn leading_record(text: &str, last_value_end: Option<usize>) -> Option<Range<usize>> {
    let start = skip_trivia(text, 0, text.len());
    let start = if text[start..].starts_with('\u{feff}') {
        skip_trivia(text, start + '\u{feff}'.len_utf8(), text.len())
    } else {
        start
    };
    if !text[start..].starts_with('{') {
        return None;
    }
    let from = last_value_end.unwrap_or(start + 1);
    let mut at = from;
    loop {
        at = skip_trivia(text, at, text.len());
        match text[at..].chars().next() {
            Some('}') => return Some(start..at + 1),
            Some(c) => at += c.len_utf8(),
            None => return Some(start..text.len()),
        }
    }
}

/// The position of the identifier of a bare node reference `(id)` that starts at `start`.
fn reference_start(text: &str, start: usize, end: usize) -> usize {
    if text[start..end].starts_with('(') {
        skip_trivia(text, start + 1, end)
    } else {
        start
    }
}

/// The identifier written after the `(` at `open`: its source range (quotes included) and its
/// decoded text. `None` when no identifier follows.
fn node_identifier(
    text: &str,
    open: usize,
    end: usize,
) -> Option<(std::ops::Range<usize>, String)> {
    let b = text.as_bytes();
    if open >= end || b[open] != b'(' {
        return None;
    }
    let start = skip_trivia(text, open + 1, end);
    if start >= end {
        return None;
    }
    if b[start] == b'`' {
        let mut at = start + 1;
        let mut id = String::new();
        while at < end {
            match b[at] {
                b'`' => return Some((start..at + 1, id)),
                b'\\' if at + 1 < end => {
                    let c = text[at + 1..].chars().next()?;
                    id.push(c);
                    at += 1 + c.len_utf8();
                }
                _ => {
                    let c = text[at..].chars().next()?;
                    id.push(c);
                    at += c.len_utf8();
                }
            }
        }
        return None;
    }
    let stop = text[start..end]
        .find(|c: char| c.is_ascii_whitespace() || "()[]{}:|,\"'`".contains(c))
        .map_or(end, |n| start + n);
    (stop > start).then(|| (start..stop, text[start..stop].to_string()))
}

/// Where each identifier is first written as the start of a node `(id ...`, outside comments and
/// strings. gram-frame folds a bare `(a)` into a later definition of `a`, so a node's first
/// appearance in the file can come before its row's own text.
fn first_mentions(text: &str) -> HashMap<String, usize> {
    let b = text.as_bytes();
    let end = text.len();
    let mut seen: HashMap<String, usize> = HashMap::new();
    let mut at = 0;
    while at < end {
        match b[at] {
            b'/' if text[at..].starts_with("//") => {
                at += text[at..].find('\n').map_or(end - at, |n| n + 1);
            }
            b'/' if text[at..].starts_with("/*") => {
                at += text[at + 2..].find("*/").map_or(end - at, |n| n + 4);
            }
            q @ (b'"' | b'\'' | b'`') => {
                at += 1;
                while at < end && b[at] != q {
                    at += if b[at] == b'\\' { 2 } else { 1 };
                }
                at += 1;
            }
            b'(' => {
                if let Some((range, id)) = node_identifier(text, at, end) {
                    seen.entry(id).or_insert(range.start);
                }
                at += 1;
            }
            _ => at += 1,
        }
    }
    seen
}

fn abbreviate(text: &str) -> String {
    const MAX: usize = 24;
    if text.chars().count() <= MAX {
        text.to_string()
    } else {
        let head: String = text.chars().take(MAX).collect();
        format!("{head}...")
    }
}

/// Which kind a value is, for the homogeneous-array rule (ADR-006 section 2.2): the kind's name,
/// or the tag for a tagged value, so that a `date` and a `datetime` do not mix.
fn kind_name(v: &GramValue) -> String {
    match v {
        GramValue::Tagged(t) => t.tag().to_string(),
        other => other.kind().name().to_string(),
    }
}

fn kind_message(kind: &str) -> String {
    if kind == crate::layout::ROOT_KIND {
        return "this file describes a directory of partition files; pass the directory"
            .to_string();
    }
    unsupported_kind_message(kind)
}

fn unsupported_kind_message(kind: &str) -> String {
    format!("relate-gram loads only kind '{SUPPORTED_KIND}'; this file is kind '{kind}'")
}

/// What the annotation pass reads from the planning of nodes and relationships.
struct AnnotationContext<'a> {
    rows: &'a [Row],
    skipped: &'a [bool],
    node_index: &'a HashMap<Handle, usize>,
    rel_index: &'a HashMap<Handle, usize>,
}

struct Profile<'a> {
    src: &'a Source<'a>,
    low: &'a Lowering,
    settings: &'a LoadSettings,
    diags: Vec<Diagnostic>,
    /// The planned relationship of each frame row, for the annotations that name one.
    rel_index: HashMap<Handle, usize>,
    /// Reading a pattern of `match`, not data (ADR-026 section 2.2): the undirected arrow is
    /// accepted and a relationship needs no type.
    pattern: bool,
}

/// Apply the Relate profile to a lowered file and list what the loader writes.
pub(crate) fn build(low: &Lowering, src: &Source<'_>, settings: &LoadSettings) -> LoadPlan {
    build_as(low, src, settings, false)
}

/// [`build`] for the text of one pattern of `match`.
pub(crate) fn build_pattern(low: &Lowering, src: &Source<'_>, settings: &LoadSettings) -> LoadPlan {
    build_as(low, src, settings, true)
}

fn build_as(low: &Lowering, src: &Source<'_>, settings: &LoadSettings, pattern: bool) -> LoadPlan {
    let mut p = Profile {
        src,
        low,
        settings,
        diags: Vec::new(),
        rel_index: HashMap::new(),
        pattern,
    };
    p.check_file_name();
    let constructs = p.constructs();
    let plan = p.plan(&constructs);
    p.report_frame_diagnostics(&constructs);
    let mut diagnostics = p.diags;
    diagnostics.extend(plan.1);
    let mut plan = plan.0;
    plan.diagnostics = diagnostics;
    plan.diagnostics
        .sort_by_key(|d| d.span.map(|s| s.start).unwrap_or(usize::MAX));
    plan
}

impl Profile<'_> {
    fn frame(&self) -> &Frame {
        &self.low.frame
    }

    fn prov(&self, h: Handle) -> &RowProvenance {
        self.low
            .provenance
            .row(h)
            .expect("provenance aligns with the frame")
    }

    /// The kind of file named by its file name, `graph-name.kind.gram` (ADR-003 section 2.1).
    fn check_file_name(&mut self) {
        let Some(name) = &self.settings.file_name else {
            return;
        };
        let base = name.rsplit(['/', '\\']).next().unwrap_or(name);
        let stem = base.strip_suffix(".gram").unwrap_or(base);
        if let Some((_, kind)) = stem.rsplit_once('.') {
            if kind != SUPPORTED_KIND {
                self.diags.push(Diagnostic::error_without_span(
                    code::FILE_KIND,
                    unsupported_kind_message(kind),
                ));
            }
        }
    }

    /// Annotations and subject patterns, outermost only (ADR-007 section 2.4, ADR-016 section 2.2).
    fn constructs(&mut self) -> Vec<Construct> {
        let mut all: Vec<Construct> = Vec::new();
        let classes = classify(self.frame());
        let annotations_on = self.settings.extensions.annotations();
        for (i, _) in self.frame().rows().iter().enumerate().skip(1) {
            let prov = self.prov(i as Handle);
            // With the extension on, a row of one member is an annotation, read in `annotations`.
            let is_annotation = classes[i] == GraphClass::Annotation;
            if annotations_on && is_annotation {
                continue;
            }
            match prov.spelling {
                Spelling::Bracket => all.push(Construct {
                    range: prov.span.clone(),
                    code: code::CONSTRUCT_SUBJECT_PATTERN,
                    message: if is_annotation {
                        "subject patterns are not supported; a pattern with one member is an \
                         annotation, which the `annotations` extension accepts \
                         (`--extension annotations`)"
                    } else {
                        "subject patterns are not supported"
                    },
                }),
                Spelling::AnnotationShorthand => all.push(Construct {
                    range: prov.span.clone(),
                    code: code::CONSTRUCT_ANNOTATION,
                    message: "annotations are not supported; the `annotations` extension \
                              accepts them (`--extension annotations`)",
                }),
                _ => {}
            }
        }
        let outer = |c: &Construct, all: &[Construct]| {
            !all.iter().any(|o| {
                !std::ptr::eq(o, c)
                    && o.range.start <= c.range.start
                    && c.range.end <= o.range.end
                    && (o.range != c.range || o.range.start < c.range.start)
            })
        };
        let mut kept: Vec<Construct> = Vec::new();
        for c in &all {
            if outer(c, &all) && !kept.iter().any(|k| k.range == c.range) {
                kept.push(Construct {
                    range: c.range.clone(),
                    code: c.code,
                    message: c.message,
                });
            }
        }
        for c in &kept {
            self.diags.push(Diagnostic::error(
                c.code,
                self.src.span(&c.range),
                c.message,
            ));
        }
        kept
    }

    fn inside(constructs: &[Construct], r: &Range<usize>) -> bool {
        constructs
            .iter()
            .any(|c| c.range.start <= r.start && r.end <= c.range.end)
    }

    /// The double colon is reported wherever it is written outside a construct.
    fn double_colon(&mut self, constructs: &[Construct], at: &Range<usize>) {
        if !Self::inside(constructs, at) {
            self.diags.push(Diagnostic::error(
                code::CONSTRUCT_DOUBLE_COLON,
                self.src.span(at),
                "a double colon is not supported; write a single colon",
            ));
        }
    }

    /// Whether the node row was written with labels or a record: Relate's notion of a definition.
    fn node_defined(&self, row: &Row, prov: &RowProvenance) -> bool {
        if prov.spelling == Spelling::BareReference {
            return false;
        }
        if !row.labels.is_empty() || !row.props.is_empty() {
            return true;
        }
        let from = prov.id_span.as_ref().map_or(prov.span.start + 1, |s| s.end);
        has_record(self.src.text, from, prov.span.end.saturating_sub(1))
    }

    fn rel_has_record(&self, row: &Row, prov: &RowProvenance) -> bool {
        if !row.props.is_empty() {
            return true;
        }
        let Some(brackets) = prov.arrow.as_ref().and_then(|a| a.brackets.as_ref()) else {
            return false;
        };
        let from = prov
            .id_span
            .as_ref()
            .map_or(brackets.start + 1, |s| s.end.max(brackets.start + 1));
        has_record(self.src.text, from, brackets.end.saturating_sub(1))
    }

    fn convert_scalar(
        &mut self,
        kind: &str,
        value: &GramValue,
        range: &Range<usize>,
    ) -> Option<Lowered> {
        let span = self.src.span(range);
        let text = self.src.slice(range).to_string();
        let reject = |this: &mut Self, c: &'static str, message: String| {
            this.diags.push(Diagnostic::error(c, span, message));
            None
        };
        match kind {
            "integer" | "hexadecimal" => match value {
                GramValue::Integer(_) => Some(Lowered::scalar(value.clone(), span)),
                _ => reject(
                    self,
                    code::VALUE_INTEGER_RANGE,
                    format!("the integer `{}` does not fit in 64 bits", abbreviate(&text)),
                ),
            },
            "decimal" => {
                let (f, lossy) = match value {
                    GramValue::Decimal(d) => (d.get(), false),
                    GramValue::BigDecimal(b) => (b.as_str().parse().unwrap_or(f64::INFINITY), true),
                    _ => (f64::INFINITY, false),
                };
                let nonzero_digits = text.chars().any(|c| ('1'..='9').contains(&c));
                if !f.is_finite() {
                    reject(
                        self,
                        code::VALUE_DECIMAL,
                        format!("the decimal `{}` is not finite as a 64-bit float", abbreviate(&text)),
                    )
                } else if f == 0.0 && nonzero_digits {
                    reject(
                        self,
                        code::VALUE_DECIMAL,
                        format!("the decimal `{}` rounds to zero as a 64-bit float", abbreviate(&text)),
                    )
                } else {
                    if lossy {
                        self.diags.push(Diagnostic::warning(
                            code::VALUE_DECIMAL_PRECISION,
                            span,
                            format!(
                                "the decimal `{}` is stored as the nearest 64-bit float, `{}`",
                                abbreviate(&text),
                                abbreviate(&f.to_string())
                            ),
                        ));
                    }
                    GramValue::decimal(f).ok().map(|v| Lowered::scalar(v, span))
                }
            }
            "boolean_literal" => Some(Lowered::scalar(value.clone(), span)),
            // The value is kept beside the error, so that one fault is reported once.
            "symbol" => {
                self.diags.push(Diagnostic::error(
                    code::VALUE_STRING_UNQUOTED,
                    span,
                    format!("a string is quoted; write `\"{}\"`", abbreviate(&text)),
                ));
                Some(Lowered::scalar(value.clone(), span))
            }
            "string_literal" => {
                if text.starts_with('`') {
                    self.diags.push(Diagnostic::error(
                        code::VALUE_STRING_BACKTICKED,
                        span,
                        "a string without a tag is written in double or single quotes",
                    ));
                }
                Some(Lowered::scalar(value.clone(), span))
            }
            "tagged_string" => {
                let GramValue::Tagged(t) = value else {
                    return reject(
                        self,
                        code::CONSTRUCT_UNSUPPORTED,
                        format!("the value `{}` ({kind}) is not supported", abbreviate(&text)),
                    );
                };
                let (tag, body) = (t.tag().to_string(), t.content().to_string());
                // A recognized tag gives a typed value, or an error: never a plain string
                // (ADR-011 sections 2.2 and 2.3).
                if let Some(recognized) = Tag::from_name(&tag) {
                    return match recognized.validate(&body) {
                        Ok(content) => GramValue::tagged(&tag, content)
                            .ok()
                            .map(|v| Lowered::scalar(v, span)),
                        Err(fault) => reject(
                            self,
                            code::VALUE_TAG_CONTENT,
                            format!("the content of the `{tag}` tag is not valid: {fault}"),
                        ),
                    };
                }
                self.diags.push(if crate::typed::TEXT_TAGS.contains(&tag.as_str()) {
                    // `check` leaves this one out: only a load has nowhere to keep the tag.
                    Diagnostic::warning(
                        code::VALUE_TAG_DROPPED,
                        span,
                        format!("the tag `{tag}` is not kept by the database; the content was loaded as a string"),
                    )
                } else {
                    Diagnostic::error(
                        code::VALUE_TAG_UNKNOWN,
                        span,
                        format!(
                            "`{}` is not a known tag; the known tags are: {}",
                            abbreviate(&tag),
                            crate::typed::known_tags()
                        ),
                    )
                });
                Some(Lowered::scalar(GramValue::string(body), span))
            }
            "range" => reject(
                self,
                code::VALUE_RANGE,
                format!("the range `{text}` has no Cypher type; write the bounds as separate properties"),
            ),
            "measurement" => reject(
                self,
                code::VALUE_MEASUREMENT,
                format!("the measurement `{text}` has no Cypher type; write it as a number and a unit property"),
            ),
            "map" => reject(
                self,
                code::VALUE_MAP,
                "a nested map has no Cypher type; write its entries as separate properties".to_string(),
            ),
            "octal" => reject(
                self,
                code::VALUE_OCTAL,
                format!("the octal literal `{text}` is ambiguous; write the value in decimal or hexadecimal"),
            ),
            other => reject(
                self,
                code::CONSTRUCT_UNSUPPORTED,
                format!("the value `{}` ({other}) is not supported", abbreviate(&text)),
            ),
        }
    }

    fn convert_array(
        &mut self,
        value: &GramValue,
        range: &Range<usize>,
        items: &[ItemProvenance],
    ) -> Option<Lowered> {
        let span = self.src.span(range);
        let GramValue::Array(values) = value else {
            return None;
        };
        let values: Vec<&GramValue> = values.iter().collect();
        let all_embeddings = !values.is_empty()
            && values.iter().zip(items).all(|(v, i)| {
                i.node_kind == "tagged_string"
                    && matches!(v, GramValue::Tagged(t) if t.tag() == "embedding")
            });
        if all_embeddings {
            self.diags.push(Diagnostic::error(
                code::VALUE_TAG_CONTENT,
                span,
                "an array of embeddings has no Relate type; write one property per vector",
            ));
            return None;
        }
        let mut converted: Vec<(Lowered, &ItemProvenance)> = Vec::new();
        let mut ok = true;
        for (v, item) in values.iter().zip(items) {
            match self.convert_scalar(&item.node_kind, v, &item.span) {
                Some(l) => converted.push((l, item)),
                None => ok = false,
            }
        }
        if !ok {
            return None;
        }
        if let Some((first, _)) = converted.first() {
            let want = kind_name(&first.value);
            if let Some((v, at)) = converted.iter().find(|(v, _)| kind_name(&v.value) != want) {
                self.diags.push(Diagnostic::error(
                    code::VALUE_ARRAY_MIXED,
                    self.src.span(&at.span),
                    format!(
                        "an array holds one kind of value; found a {} after {} value(s)",
                        kind_name(&v.value),
                        want
                    ),
                ));
                return None;
            }
        }
        let spans: Vec<Span> = converted
            .iter()
            .map(|(_, i)| self.src.span(&i.span))
            .collect();
        Some(Lowered {
            value: GramValue::array(converted.into_iter().map(|(v, _)| v.value)),
            span,
            items: spans,
        })
    }

    /// One property value, from the row's value and the provenance of how it was written.
    fn convert_value(&mut self, row: &Row, p: &PropProvenance) -> Option<Lowered> {
        let value = row.props.get(&p.key)?;
        if p.value_node_kind == "array" {
            self.convert_array(value, &p.value_span, &p.array_items)
        } else {
            self.convert_scalar(&p.value_node_kind, value, &p.value_span)
        }
    }

    /// A row's properties as ordered pairs, checking each key (ADR-006 section 2.4, ADR-001
    /// section 2.8). Properties are in the order the author wrote them.
    fn convert_props(
        &mut self,
        h: Handle,
        row: &Row,
        constructs: &[Construct],
    ) -> Vec<(String, Lowered)> {
        let mut out: Vec<(String, Lowered)> = Vec::new();
        let props = self.low.provenance.props_of(h).to_vec();
        for p in &props {
            if p.sep == LabelSep::Double {
                self.double_colon(constructs, &p.sep_span);
            }
            let key_span = self.src.span(&p.key_span);
            let mut key_ok = true;
            if p.key.is_empty() {
                self.diags.push(Diagnostic::error(
                    code::KEY_EMPTY,
                    key_span,
                    "a property key cannot be empty",
                ));
                key_ok = false;
            } else if p.key.starts_with('@') {
                self.diags.push(Diagnostic::error(
                    code::KEY_RESERVED,
                    key_span,
                    format!(
                        "the key `{}` is reserved: keys that start with `@` are written by the loader",
                        p.key
                    ),
                ));
                key_ok = false;
            }
            let converted = self.convert_value(row, p);
            if let (true, Some(v)) = (key_ok, converted) {
                out.push((p.key.clone(), v));
            }
        }
        out
    }

    /// The top-level record: check `kind`, check the values, report what is not stored (ADR-003).
    fn header(&mut self, constructs: &[Construct]) {
        let Some(row) = self.frame().row(0) else {
            return;
        };
        let row = row.clone();
        let props = self.low.provenance.props_of(0).to_vec();
        let layout_root = matches!(row.props.get("kind"),
            Some(GramValue::String(k)) if k == crate::layout::ROOT_KIND);
        for p in &props {
            if p.key != "kind" {
                continue;
            }
            let kind = match (p.value_node_kind.as_str(), row.props.get("kind")) {
                ("string_literal" | "symbol", Some(GramValue::String(s))) => Some(s.clone()),
                ("tagged_string", Some(GramValue::Tagged(t)))
                    if crate::typed::TEXT_TAGS.contains(&t.tag()) =>
                {
                    Some(t.content().to_string())
                }
                _ => None,
            };
            if kind.as_deref() != Some(SUPPORTED_KIND) {
                let shown = kind.unwrap_or_else(|| self.src.slice(&p.value_span).to_string());
                self.diags.push(Diagnostic::error(
                    code::FILE_KIND,
                    self.src.span(&p.value_span),
                    kind_message(&shown),
                ));
            }
        }
        let stored = self.convert_props(0, &row, constructs);
        let keys: Vec<&str> = stored
            .iter()
            .map(|(k, _)| k.as_str())
            .filter(|k| *k != "kind")
            .filter(|k| !(layout_root && matches!(*k, "files" | "partition")))
            .collect();
        if !keys.is_empty() {
            let last = props.last().map(|p| p.value_span.end);
            if let Some(record) = leading_record(self.src.text, last) {
                self.diags.push(Diagnostic::warning(
                    code::FILE_RECORD_NOT_STORED,
                    self.src.span(&record),
                    format!(
                        "the record's properties are not stored: {}",
                        keys.join(", ")
                    ),
                ));
            }
        }
    }

    /// The nodes and relationships in order of first appearance, with Relate's element rules
    /// applied. Returns the plan and the diagnostics found while building it.
    fn plan(&mut self, constructs: &[Construct]) -> (LoadPlan, Vec<Diagnostic>) {
        self.header(constructs);
        let rows = self.frame().rows().to_vec();
        let n = rows.len();
        let skipped: Vec<bool> = (0..n)
            .map(|h| {
                h == 0 || {
                    let r = &self.prov(h as Handle).span;
                    Self::inside(constructs, r)
                }
            })
            .collect();

        // Where each node first appears: its own text, or the end of a hop that names it.
        let mut appears: Vec<(usize, u8)> = (0..n)
            .map(|h| (self.prov(h as Handle).span.start, 0))
            .collect();
        for h in 1..n {
            let prov = self.prov(h as Handle);
            if skipped[h] || prov.spelling != Spelling::Arrow {
                continue;
            }
            let hop = prov.span.start;
            let backward = prov
                .arrow
                .as_ref()
                .is_some_and(|a| a.direction == Direction::Backward);
            for (side, m) in rows[h].members.iter().enumerate().take(2) {
                // The member list runs from source to target; a left arrow writes the target first.
                let at = (hop, if backward { 1 - side as u8 } else { side as u8 });
                let m = *m as usize;
                if m < n && at < appears[m] {
                    appears[m] = at;
                }
            }
        }

        // A bare `(a)` before the definition of `a` is not a row of its own.
        let mentions = first_mentions(self.src.text);
        for h in 1..n {
            if let Some(at) = rows[h].id.as_ref().and_then(|id| mentions.get(id)) {
                if (*at, 0) < appears[h] {
                    appears[h] = (*at, 0);
                }
            }
        }

        let mut plan = LoadPlan::default();
        let mut extra: Vec<Diagnostic> = Vec::new();
        let mut node_index: HashMap<Handle, usize> = HashMap::new();
        let mut node_rows: Vec<usize> = (1..n)
            .filter(|&h| {
                !skipped[h]
                    && matches!(
                        self.prov(h as Handle).spelling,
                        Spelling::Node | Spelling::BareReference
                    )
            })
            .collect();
        node_rows.sort_by_key(|&h| appears[h]);
        for h in node_rows {
            let prov = self.prov(h as Handle).clone();
            let row = &rows[h];
            for (sep, span) in prov.label_seps.iter().zip(&prov.label_sep_spans) {
                if *sep == LabelSep::Double {
                    self.double_colon(constructs, span);
                }
            }
            let defined = self.node_defined(row, &prov);
            let props = self.convert_props(h as Handle, row, constructs);
            node_index.insert(h as Handle, plan.nodes.len());
            plan.nodes.push(PlannedNode {
                key: row.id.clone(),
                labels: row.labels.clone(),
                props,
                span: self.src.span(&prov.span),
                defined,
            });
        }

        let mut rel_rows: Vec<usize> = (1..n)
            .filter(|&h| !skipped[h] && self.prov(h as Handle).spelling == Spelling::Arrow)
            .collect();
        rel_rows.sort_by_key(|&h| self.prov(h as Handle).span.start);
        for h in rel_rows {
            self.relationship(
                h as Handle,
                &rows,
                &node_index,
                constructs,
                &mut plan,
                &mut extra,
            );
        }
        if self.settings.extensions.annotations() {
            let rel_index = std::mem::take(&mut self.rel_index);
            let ctx = AnnotationContext {
                rows: &rows,
                skipped: &skipped,
                node_index: &node_index,
                rel_index: &rel_index,
            };
            self.annotations(&ctx, constructs, &mut plan, &mut extra);
        }

        self.check_identity_properties(&mut plan);
        for r in plan.rels.iter().filter(|_| !self.pattern) {
            if let (Some(key), None) = (&r.key, &r.rel_type) {
                let at = self
                    .low
                    .frame
                    .handle_of(key)
                    .map(|h| self.prov(h))
                    .and_then(|p| p.id_span.clone())
                    .map(|s| self.src.span(&s))
                    .unwrap_or(r.span);
                extra.push(Diagnostic::error(
                    code::ID_REL_NEVER_DEFINED,
                    at,
                    format!("the relationship `{key}` is referenced but never defined, so it has no type"),
                ));
            }
        }
        (plan, extra)
    }

    /// One relationship (a hop of a chain): the arrow forms of ADR-008 sections 2.1 to 2.3, and its
    /// endpoints.
    fn relationship(
        &mut self,
        h: Handle,
        rows: &[Row],
        node_index: &HashMap<Handle, usize>,
        constructs: &[Construct],
        plan: &mut LoadPlan,
        extra: &mut Vec<Diagnostic>,
    ) {
        let row = &rows[h as usize];
        let prov = self.prov(h).clone();
        let Some(arrow) = prov.arrow.clone() else {
            return;
        };
        let span = self.src.span(&arrow.span);
        for (sep, sp) in prov.label_seps.iter().zip(&prov.label_sep_spans) {
            if *sep == LabelSep::Double {
                self.double_colon(constructs, sp);
            }
        }

        // An endpoint that is not a node is an identifier used as the other kind (ADR-001).
        for (side, m) in row.members.iter().enumerate().take(2) {
            let Some(member) = rows.get(*m as usize) else {
                continue;
            };
            let mp = self.prov(*m);
            if member.id.is_none()
                || matches!(mp.spelling, Spelling::Node | Spelling::BareReference)
            {
                continue;
            }
            let id = member.id.clone().unwrap_or_default();
            // Members run source to target, so a left arrow writes the target first.
            let written_left = (side == 0) != (arrow.direction == Direction::Backward);
            let open = if written_left {
                prov.span.start
            } else {
                skip_trivia(self.src.text, arrow.span.end, prov.span.end)
            };
            let used = node_identifier(self.src.text, open, prov.span.end)
                .map(|(r, _)| r)
                .unwrap_or_else(|| {
                    let at = reference_start(self.src.text, prov.span.start, prov.span.end);
                    at..at + id.len().max(1)
                });
            let defined = mp
                .id_span
                .clone()
                .unwrap_or(mp.span.start..mp.span.start + id.len().max(1));
            let first_is_rel = defined.start < used.start;
            let (at, first) = if first_is_rel {
                (used, defined)
            } else {
                (defined, used)
            };
            let was = if first_is_rel {
                "a relationship"
            } else {
                "a node"
            };
            extra.push(
                Diagnostic::error(
                    code::ID_KIND_CONFLICT,
                    self.src.span(&at),
                    format!("`{id}` was first used as {was} and cannot be used as the other kind"),
                )
                .with_related("first used here", self.src.span(&first)),
            );
        }

        if arrow.family != ArrowFamily::Single {
            self.diags.push(Diagnostic::error(
                code::REL_ARROW_FAMILY,
                span,
                "fat and wavy arrows are not data relationships; use a thin arrow (`-->`)",
            ));
            return;
        }
        match arrow.direction {
            Direction::Undirected if !self.pattern => {
                self.diags.push(Diagnostic::error(
                    code::REL_UNDIRECTED,
                    span,
                    "an undirected arrow has no direction in Cypher; write a right or left arrow",
                ));
                return;
            }
            Direction::Both => {
                self.diags.push(Diagnostic::error(
                    code::REL_BIDIRECTIONAL,
                    span,
                    "a bidirectional arrow has no direction in Cypher; write a right or left arrow",
                ));
                return;
            }
            _ => {}
        }
        let has_record = self.rel_has_record(row, &prov);
        let labels = &row.labels;
        if labels.len() > 1 {
            self.diags.push(Diagnostic::error(
                code::REL_MANY_LABELS,
                span,
                format!(
                    "a relationship has exactly one type; this one has {}: {}",
                    labels.len(),
                    labels.join(", ")
                ),
            ));
            return;
        }
        if !self.pattern && labels.is_empty() && (has_record || row.id.is_none()) {
            self.diags.push(Diagnostic::error(
                code::REL_NO_TYPE,
                span,
                "a relationship needs a type; write one, for example `-[:KNOWS]->`",
            ));
            return;
        }
        let (Some(&l), Some(&r)) = (row.members.first(), row.members.get(1)) else {
            return;
        };
        let (Some(&left), Some(&right)) = (node_index.get(&l), node_index.get(&r)) else {
            return;
        };
        // gram-frame lists the endpoints of a relationship from its source to its target.
        let (start, end) = (left, right);
        let props = self.convert_props(h, row, constructs);
        plan.rels.push(PlannedRel {
            key: row.id.clone(),
            rel_type: labels.first().cloned(),
            start,
            end,
            props,
            span,
            defined: !labels.is_empty() || has_record,
            annotation: None,
        });
        self.rel_index.insert(h, plan.rels.len() - 1);
    }

    /// The annotations of the file, as relationships (ADR-019 sections 2.2 and 2.3): each is read
    /// from a frame row of class annotation, either spelling, after every relationship is planned
    /// so that a relationship annotation finds its target.
    fn annotations(
        &mut self,
        ctx: &AnnotationContext<'_>,
        constructs: &[Construct],
        plan: &mut LoadPlan,
        extra: &mut Vec<Diagnostic>,
    ) {
        let classes = classify(self.frame());
        let n = ctx.rows.len();
        let mut rows: Vec<usize> = (1..n)
            .filter(|&h| {
                !ctx.skipped[h]
                    && classes[h] == GraphClass::Annotation
                    && matches!(
                        self.prov(h as Handle).spelling,
                        Spelling::Bracket | Spelling::AnnotationShorthand
                    )
            })
            .collect();
        rows.sort_by_key(|&h| self.prov(h as Handle).span.start);
        let mut anonymous: HashMap<AnonymousKey, Span> = HashMap::new();
        for h in rows {
            let row = &ctx.rows[h];
            let prov = self.prov(h as Handle).clone();
            let span = self.src.span(&prov.span);
            if row.labels.len() > 1 {
                let first = prov.label_spans.get(1).map_or(prov.span.start, |s| s.start);
                let last = prov.label_spans.last().map_or(prov.span.end, |s| s.end);
                extra.push(Diagnostic::error(
                    code::ANNOTATION_LABELS,
                    self.src.span(&(first..last)),
                    format!(
                        "an annotation has at most one label; this one has {}: {}",
                        row.labels.len(),
                        row.labels.join(", ")
                    ),
                ));
                continue;
            }
            for (sep, sp) in prov.label_seps.iter().zip(&prov.label_sep_spans) {
                if *sep == LabelSep::Double {
                    self.double_colon(constructs, sp);
                }
            }
            let Some(&member) = row.members.first() else {
                continue;
            };
            let m = member as usize;
            let (start, end, annotates) = match classes.get(m) {
                Some(GraphClass::Annotation) => {
                    let inner = self.src.span(&self.prov(member).span);
                    extra.push(
                        Diagnostic::error(
                            code::ANNOTATION_NESTED,
                            span,
                            "an annotation of an annotation is not supported; annotate a node or a relationship",
                        )
                        .with_related("the inner annotation", inner),
                    );
                    continue;
                }
                Some(GraphClass::Node) => match ctx.node_index.get(&member) {
                    Some(&node) => (node, node, Annotates::Node),
                    None => continue,
                },
                Some(GraphClass::Relationship) => {
                    let Some(&t) = ctx.rel_index.get(&member) else {
                        continue;
                    };
                    let target = &plan.rels[t];
                    match rel_identity(target, self.settings) {
                        Some(identity) => {
                            (target.start, target.end, Annotates::Relationship(identity))
                        }
                        None => {
                            extra.push(
                                Diagnostic::error(
                                    code::ANNOTATION_ANONYMOUS_TARGET,
                                    span,
                                    "an annotation of a relationship needs the relationship to have an identifier, \
                                     so that the annotation can name it; write `[id:Type]` or give it the identity property",
                                )
                                .with_related("the relationship", target.span),
                            );
                            continue;
                        }
                    }
                }
                _ => {
                    extra.push(Diagnostic::error(
                        code::ANNOTATION_TARGET,
                        span,
                        "an annotation targets one node or one relationship, not a path or a pattern of several members",
                    ));
                    continue;
                }
            };
            let props = self.convert_props(h as Handle, row, constructs);
            let rel = PlannedRel {
                key: row.id.clone(),
                rel_type: Some(match row.labels.first() {
                    Some(label) => format!("@{label}"),
                    None => "@".to_string(),
                }),
                start,
                end,
                props,
                span,
                defined: true,
                annotation: Some(annotates),
            };
            // An annotation without an identity is matched by its target and type, so a file
            // may hold one such annotation of a type per target (ADR-019 section 2.3).
            if rel_identity(&rel, self.settings).is_none() {
                let key = rel.anonymous_key();
                if let Some(first) = anonymous.get(&key) {
                    extra.push(
                        Diagnostic::error(
                            code::ANNOTATION_DUPLICATE,
                            span,
                            "an annotation without an identifier is matched by its target and type, so there can be only one of this type here; give each an identifier, or merge them",
                        )
                        .with_related("the first one", *first),
                    );
                    continue;
                }
                anonymous.insert(key, span);
            }
            plan.rels.push(rel);
        }
    }

    /// With an identity property configured: a definition without a usable value
    /// is anonymous and reported, and two elements with one value are an error
    /// (ADR-001 section 2.10).
    fn check_identity_properties(&mut self, plan: &mut LoadPlan) {
        let settings = self.settings;
        if let Some(p) = settings.node_id_property.clone() {
            let mut first: HashMap<String, Span> = HashMap::new();
            for n in &plan.nodes {
                if !n.defined {
                    continue;
                }
                match node_identity(n, settings) {
                    None => self.diags.push(Diagnostic::warning(
                        code::ID_PROPERTY_MISSING,
                        n.span,
                        format!("this node has no usable `{p}` value, so it has no identity and is loaded as a new node"),
                    )),
                    Some(text) => {
                        if let Some(f) = first.get(&text) {
                            self.diags.push(
                                Diagnostic::error(
                                    code::ID_DUPLICATE_DEFINITION,
                                    n.span,
                                    format!("two nodes have the same `{p}` value `{text}`"),
                                )
                                .with_related("first node with this value", *f),
                            );
                        } else {
                            first.insert(text, n.span);
                        }
                    }
                }
            }
        }
        if let Some(p) = settings.relationship_id_property.clone() {
            let mut first: HashMap<String, Span> = HashMap::new();
            for r in &plan.rels {
                // An annotation without the property is matched by target and type instead.
                if !r.defined || (r.annotation.is_some() && rel_identity(r, settings).is_none()) {
                    continue;
                }
                match rel_identity(r, settings) {
                    None => self.diags.push(Diagnostic::warning(
                        code::ID_PROPERTY_MISSING,
                        r.span,
                        format!("this relationship has no usable `{p}` value, so it has no identity and is loaded as a new relationship"),
                    )),
                    Some(text) => {
                        if let Some(f) = first.get(&text) {
                            self.diags.push(
                                Diagnostic::error(
                                    code::ID_DUPLICATE_DEFINITION,
                                    r.span,
                                    format!("two relationships have the same `{p}` value `{text}`"),
                                )
                                .with_related("first relationship with this value", *f),
                            );
                        } else {
                            first.insert(text, r.span);
                        }
                    }
                }
            }
        }
    }

    /// The diagnostics gram-frame itself reports that the profile maps (ADR-016 section 2.2).
    fn report_frame_diagnostics(&mut self, constructs: &[Construct]) {
        let found = self.low.diagnostics.clone();
        let mut mapped_invalid: Vec<Range<usize>> = Vec::new();
        for d in &found {
            if Self::inside(constructs, &d.span) {
                continue;
            }
            let at = d.focus_span.clone().unwrap_or_else(|| d.span.clone());
            let related = |this: &Self, diag: Diagnostic| -> Diagnostic {
                match d.related.first() {
                    Some(r) => diag.with_related(r.label.clone(), this.src.span(&r.span)),
                    None => diag,
                }
            };
            match d.code {
                FrameCode::DuplicateKey => {
                    let key = d.message.split('"').nth(1).unwrap_or("").to_string();
                    let diag = if d.message.starts_with("map key") {
                        // A map value is rejected whole; its keys are not read (ADR-006 section 2.1).
                        let open = map_start(self.src.text, d.span.start);
                        Diagnostic::error(
                            code::VALUE_MAP,
                            self.src.span(&(open..open + 1)),
                            "a nested map has no Cypher type; write its entries as separate properties",
                        )
                    } else {
                        related(
                            self,
                            Diagnostic::error(
                                code::KEY_DUPLICATE,
                                self.src.span(&d.span),
                                format!("the key `{key}` is repeated in one record"),
                            ),
                        )
                    };
                    self.diags.push(diag);
                }
                FrameCode::DuplicateDefinition => {
                    let what = match d.dropped {
                        Some(Spelling::Node) | None => "node",
                        _ => "relationship",
                    };
                    let (message, label) = if what == "node" {
                        (
                            "this node is defined twice; define it once and refer to it elsewhere as `(id)`",
                            "first defined here",
                        )
                    } else {
                        (
                            "this relationship is defined twice; define it once and refer to it elsewhere as `[id]`",
                            "first defined here",
                        )
                    };
                    let mut diag = Diagnostic::error(
                        code::ID_DUPLICATE_DEFINITION,
                        self.src.span(&at),
                        message,
                    );
                    if let Some(r) = d.related.first() {
                        diag = diag.with_related(label, self.src.span(&r.span));
                    }
                    self.diags.push(diag);
                }
                FrameCode::EndpointConflict => {
                    let diag = related(
                        self,
                        Diagnostic::error(
                            code::ID_ENDPOINTS_DIFFER,
                            self.src.span(&at),
                            "this relationship connects different nodes than its first appearance",
                        ),
                    );
                    self.diags.push(diag);
                }
                FrameCode::ContainmentCycle => {
                    let id = self.src.slice(&at).to_string();
                    let mut diag = Diagnostic::error(
                        code::ID_KIND_CONFLICT,
                        self.src.span(&at),
                        format!(
                            "`{id}` was first used as a node and cannot be used as the other kind"
                        ),
                    );
                    // The relationship names itself as an endpoint: the first use is that node, at the
                    // left end of the hop.
                    let first = reference_start(self.src.text, d.span.start, d.span.end);
                    diag = diag.with_related(
                        "first used here",
                        self.src.span(&(first..first + id.len().max(1))),
                    );
                    self.diags.push(diag);
                }
                FrameCode::UnresolvedMember => self.diags.push(Diagnostic::error(
                    code::CONSTRUCT_SUBJECT_PATTERN,
                    self.src.span(&d.span),
                    "subject patterns are not supported",
                )),
                FrameCode::InvalidValue => mapped_invalid.push(d.span.clone()),
                // gram-frame drops a pattern nested past its limit with every element that holds it
                // (gram-frame ADR-010); the load never goes on without them.
                FrameCode::NestingTooDeep => self.diags.push(Diagnostic::error(
                    code::CONSTRUCT_UNSUPPORTED,
                    self.src.span(&at),
                    "patterns nested this deeply are not supported; flatten the document",
                )),
                // Syntax errors are handled before the profile runs; a reference-only node is
                // found from the rows, with Relate's own notion of a definition.
                FrameCode::SyntaxError
                | FrameCode::MissingToken
                | FrameCode::UnresolvedReference => {}
            }
        }
        // A value gram-frame could not lower has no row property to classify; it is never silently
        // accepted.
        for span in mapped_invalid {
            let already = self.diags.iter().any(|d| {
                d.is_error()
                    && d.span.is_some_and(|s| {
                        s.start >= span.start - self.src.base && s.start <= span.end - self.src.base
                    })
            });
            if !already {
                self.diags.push(Diagnostic::error(
                    code::CONSTRUCT_UNSUPPORTED,
                    self.src.span(&span),
                    format!(
                        "the value `{}` is not supported",
                        abbreviate(self.src.slice(&span))
                    ),
                ));
            }
        }
    }
}

/// The `{` of the map that holds the offset `at`: the nearest unmatched open brace before it.
fn map_start(text: &str, at: usize) -> usize {
    let mut depth = 0usize;
    for (i, c) in text[..at].char_indices().rev() {
        match c {
            '}' => depth += 1,
            '{' if depth == 0 => return i,
            '{' => depth -= 1,
            _ => {}
        }
    }
    at
}

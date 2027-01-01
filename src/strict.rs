//! The strict check: several inputs read as one graph in one identifier space (ADR-020).
//!
//! Each input is read and planned as `check` does (`read::read`), and the plans are then joined by
//! identifier. The join finds what no single file can: a node that no input defines, an identifier
//! defined in two inputs, an identifier used as both a node and a relationship, and a relationship
//! whose appearances in different inputs name different endpoints. It reads text only; no database
//! is involved.

use crate::diagnostics::{code, Diagnostic, LineIndex, Span};
use crate::layout;
use crate::profile::{LoadPlan, PlannedNode, PlannedRel};
use crate::read;
use crate::settings::LoadSettings;
use gram_frame::lower;
use std::collections::HashMap;

/// One input of a strict check: its name (for messages and the file-kind check) and its bytes.
#[derive(Clone, Copy, Debug)]
pub struct Input<'a> {
    pub name: &'a str,
    pub bytes: &'a [u8],
}

/// Options of the strict check beyond the load settings (ADR-020 section 2.5).
#[derive(Clone, Copy, Debug, Default)]
pub struct SetOptions {
    /// Report every element that has no identifier as an error (`id.missing`).
    pub require_ids: bool,
}

/// A diagnostic and the input it belongs to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SetDiagnostic {
    /// The index of the input in the list given to [`check_set`].
    pub input: usize,
    pub diagnostic: Diagnostic,
}

/// What a strict check found, ordered by input and then position.
#[derive(Clone, Debug, Default)]
pub struct SetReport {
    pub diagnostics: Vec<SetDiagnostic>,
}

impl SetReport {
    pub fn has_errors(&self) -> bool {
        self.diagnostics.iter().any(|d| d.diagnostic.is_error())
    }
}

/// Where something was first seen or defined.
#[derive(Clone, Copy)]
struct Place {
    input: usize,
    span: Span,
}

struct RelDef {
    place: Place,
    start: Option<String>,
    end: Option<String>,
}

fn at(inputs: &[Input], p: Place) -> String {
    format!("{}:{}:{}", inputs[p.input].name, p.span.line, p.span.column)
}

/// The path of `name` below `dir`, when it is below it.
fn below<'a>(name: &'a str, dir: &str) -> Option<&'a str> {
    let rest = name.strip_prefix(dir)?;
    if dir.ends_with('/') {
        Some(rest)
    } else {
        rest.strip_prefix('/')
    }
}

/// A layout directory among the inputs: its path and the number of files its root file declares.
struct Layout<'a> {
    dir: &'a str,
    files: Option<u32>,
}

fn endpoint_keys(plan: &LoadPlan, r: &PlannedRel) -> (Option<String>, Option<String>) {
    let key = |i: usize| plan.nodes.get(i).and_then(|n: &PlannedNode| n.key.clone());
    (key(r.start), key(r.end))
}

/// The identifier in an `id.rel-never-defined` message ("the relationship `r` is referenced ...").
fn never_defined_key(message: &str) -> Option<&str> {
    let rest = message.strip_prefix("the relationship `")?;
    rest.rsplit_once("` is referenced").map(|(key, _)| key)
}

/// `id.missing` for every node and relationship of `plan` that has no identifier. Annotation
/// relationships are not elements of their own and are skipped.
fn missing_ids_in(plan: &LoadPlan) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    for n in plan.nodes.iter().filter(|n| n.key.is_none()) {
        out.push(Diagnostic::error(
            code::ID_MISSING,
            n.span,
            "this node has no identifier; give every element one",
        ));
    }
    for r in plan
        .rels
        .iter()
        .filter(|r| r.key.is_none() && r.annotation.is_none())
    {
        out.push(Diagnostic::error(
            code::ID_MISSING,
            r.span,
            "this relationship has no identifier; give every element one",
        ));
    }
    out
}

/// The storage rules for one partition file of a layout: the identifier shape of every defined
/// element (ADR-023 section 2.7) and, when the file is a partition file of a known layout, that
/// every defined element is in the file its partition key selects (ADR-022 section 2.6).
fn storage_rules(
    plan: &LoadPlan,
    files: Option<u32>,
    partition: Option<u32>,
    mut report: impl FnMut(Diagnostic),
) {
    let misplaced = |key: &str, what: &str, span: Span, report: &mut dyn FnMut(Diagnostic)| {
        let (Some(files), Some(here)) = (files, partition) else {
            return;
        };
        let belongs = layout::partition_of_identifier(key, files);
        if belongs != here {
            report(Diagnostic::error(
                code::LAYOUT_MISPLACED,
                span,
                format!(
                    "the {what} `{key}` is in `{}` but belongs in `{}`",
                    layout::file_name(here, files),
                    layout::file_name(belongs, files)
                ),
            ));
        }
    };
    for n in plan.nodes.iter().filter(|n| n.defined) {
        let Some(key) = &n.key else { continue };
        let shape = layout::node_shape(key);
        let tilde = shape.iter().any(|(c, _)| *c == code::ID_TILDE_IN_NODE);
        for (c, m) in shape {
            report(Diagnostic::error(c, n.span, m));
        }
        if !tilde {
            misplaced(key, "node", n.span, &mut report);
        }
    }
    for r in plan
        .rels
        .iter()
        .filter(|r| r.defined && r.annotation.is_none())
    {
        let Some(key) = &r.key else { continue };
        let start = plan.nodes.get(r.start).and_then(|n| n.key.as_deref());
        let shape = layout::relationship_shape(key, start);
        let bad = shape.iter().any(|(c, _)| *c != code::ID_PREFIX_SHAPE);
        for (c, m) in shape {
            report(Diagnostic::error(c, r.span, m));
        }
        if !bad {
            misplaced(key, "relationship", r.span, &mut report);
        }
    }
}

/// The `id.missing` errors of one file read on its own (`check --require-ids` without `--join`,
/// ADR-020 section 2.5). A file that does not read gives none; `check` already reports why.
pub fn missing_ids(source: &[u8], settings: &LoadSettings) -> Vec<Diagnostic> {
    read::read(source, settings)
        .map(|plan| missing_ids_in(&plan))
        .unwrap_or_default()
}

/// Check `inputs` as one graph (ADR-020 sections 2.2 and 2.3).
///
/// Returns an error for settings the strict check does not accept: identity from a property makes
/// a gram identifier mean something only inside its own file (ADR-001 section 2.10), so the
/// cross-input rules would have nothing to check (ADR-020 section 2.1).
pub fn check_set(
    inputs: &[Input],
    settings: &LoadSettings,
    options: &SetOptions,
) -> Result<SetReport, String> {
    check_set_layouts(inputs, settings, options, &[])
}

/// [`check_set`] with layout directories among the inputs (ADR-020 section 7). The inputs below
/// such a directory are read with the storage rules: `--require-ids`, the layout codes of
/// ADR-022 section 2.6 and the identifier-shape codes of ADR-023 section 2.7. The directory's
/// root file is one of the inputs; it is checked as a root and not read as part of the graph.
pub fn check_set_layouts(
    inputs: &[Input],
    settings: &LoadSettings,
    options: &SetOptions,
    layout_dirs: &[&str],
) -> Result<SetReport, String> {
    check_set_with(inputs, settings, options, layout_dirs, None, &mut |_, _| {})
}

/// The position of the header record of a file read as `low`, when it has one.
pub(crate) fn record_span(bytes: &[u8], low: &gram_frame::Lowering) -> Option<Span> {
    let prov = low.provenance.rows().first()?;
    if prov.record_span.is_none() && low.frame.rows().first()?.props.is_empty() {
        return None;
    }
    let body = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF][..]).unwrap_or(bytes);
    let base = bytes.len() - body.len();
    let at = prov.record_span.clone().unwrap_or(0..0);
    Some(
        LineIndex::new(body, base).span(at.start.saturating_sub(base), at.end.saturating_sub(base)),
    )
}

/// Whether the file opens with a header record.
pub fn has_record(bytes: &[u8]) -> bool {
    record_range(bytes).is_some()
}

/// The bytes of the header record of a file, when it has one and reads without a syntax error.
fn record_range(bytes: &[u8]) -> Option<std::ops::Range<usize>> {
    // A record is the first thing in a file, after comments.
    let mut rest = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF][..]).unwrap_or(bytes);
    loop {
        rest = rest.trim_ascii_start();
        if rest.starts_with(b"//") {
            let end = rest.iter().position(|b| *b == b'\n').unwrap_or(rest.len());
            rest = &rest[end..];
        } else if rest.starts_with(b"/**") {
            let end = rest[3..].windows(2).position(|w| w == b"*/")?;
            rest = &rest[3 + end + 2..];
        } else {
            break;
        }
    }
    if !rest.starts_with(b"{") {
        return None;
    }
    let text = std::str::from_utf8(bytes).ok()?;
    lower(text).provenance.rows().first()?.record_span.clone()
}

/// The files of one graph as one text, to be read as a single file: the header record, which may
/// be in any of them, is put first (ADR-020 section 8). The comments above it move with it, and
/// the comments after a file's last element move to the end (ADR-021 section 2.7).
pub fn joined_text(files: &[Input]) -> Vec<u8> {
    let mut record: Vec<u8> = Vec::new();
    let mut body: Vec<u8> = Vec::new();
    let mut tails: Vec<u8> = Vec::new();
    for (i, file) in files.iter().enumerate() {
        let bytes = file
            .bytes
            .strip_prefix(&[0xEF, 0xBB, 0xBF][..])
            .unwrap_or(file.bytes);
        let bytes = match std::str::from_utf8(bytes) {
            Ok(text) => {
                let (kept, tail) = bytes.split_at(crate::comments::tail_start(text));
                if !tail.is_empty() {
                    tails.extend_from_slice(tail);
                    if !tails.ends_with(b"\n") {
                        tails.push(b'\n');
                    }
                }
                kept
            }
            Err(_) => bytes,
        };
        match record_range(bytes).filter(|_| i > 0 && record.is_empty()) {
            Some(r) => {
                // A comment on the record's closing line stays with it.
                let end = std::str::from_utf8(bytes)
                    .map_or(r.end, |text| crate::comments::line_end(text, r.end));
                record.extend_from_slice(&bytes[..end]);
                record.push(b'\n');
                // The line end of the record's line goes with it.
                let rest = &bytes[end..];
                let rest = rest.strip_prefix(b"\r").unwrap_or(rest);
                body.extend_from_slice(rest.strip_prefix(b"\n").unwrap_or(rest));
            }
            None => body.extend_from_slice(bytes),
        }
        if !body.ends_with(b"\n") {
            body.push(b'\n');
        }
    }
    record.extend_from_slice(&body);
    record.extend_from_slice(&tails);
    record
}

/// `file.duplicate-record` at `span`: the graph already has a header record at `first`
/// (ADR-020 section 8).
pub(crate) fn duplicate_record(span: Span, first: &str) -> Diagnostic {
    Diagnostic::error(
        code::FILE_DUPLICATE_RECORD,
        span,
        format!(
            "a second header record: the graph already has one, at {first}; a graph read from \
             several files has one header record"
        ),
    )
}

/// As [`check_set_layouts`], and `seen` is called with the index and the lowering of each input
/// that was read, as it is read, so a caller can use the same parse without the set keeping
/// every lowering alive at once.
pub(crate) fn check_set_with(
    inputs: &[Input],
    settings: &LoadSettings,
    options: &SetOptions,
    layout_dirs: &[&str],
    header_at: Option<&str>,
    seen: &mut dyn FnMut(usize, &gram_frame::Lowering),
) -> Result<SetReport, String> {
    if settings.node_id_property.is_some() || settings.relationship_id_property.is_some() {
        return Err(
            "the strict check does not take an identity property: a gram identifier resolves \
             references within its own file when identity comes from a property"
                .to_string(),
        );
    }

    // The layout directories: each root file says how many files the layout has.
    let mut layouts: Vec<Layout> = Vec::new();
    let mut out: Vec<SetDiagnostic> = Vec::new();
    let mut layout_of: Vec<Option<usize>> = vec![None; inputs.len()];
    let mut is_root: Vec<bool> = vec![false; inputs.len()];
    for dir in layout_dirs {
        let li = layouts.len();
        let mut files = None;
        for (i, input) in inputs.iter().enumerate() {
            let Some(rel) = below(input.name, dir) else {
                continue;
            };
            layout_of[i] = Some(li);
            if rel == layout::ROOT_FILE {
                is_root[i] = true;
                let (root, diags) = layout::check_root(input.bytes);
                files = root.files;
                out.extend(diags.into_iter().map(|d| SetDiagnostic {
                    input: i,
                    diagnostic: d,
                }));
            }
        }
        layouts.push(Layout { dir, files });
    }
    // The name of every other file of a layout must be the name of one of its partitions.
    let mut partition_of_file: Vec<Option<u32>> = vec![None; inputs.len()];
    for (i, input) in inputs.iter().enumerate() {
        let (Some(li), false) = (layout_of[i], is_root[i]) else {
            continue;
        };
        let Some(files) = layouts[li].files else {
            continue;
        };
        let rel = below(input.name, layouts[li].dir).unwrap_or(input.name);
        match layout::parse_file_name(rel, files) {
            Some(n) => partition_of_file[i] = Some(n),
            None => out.push(SetDiagnostic {
                input: i,
                diagnostic: Diagnostic::error_without_span(
                    code::LAYOUT_FILE_NAME,
                    format!(
                        "`{rel}` is not the name of a partition file of this layout of {files} \
                         file(s), such as `{}`; a layout directory holds `{}` and files named like \
                         that",
                        layout::file_name(0, files),
                        layout::ROOT_FILE
                    ),
                ),
            }),
        }
    }

    // Read every input; keep what each says on its own. A graph has one header record: the root
    // file of a layout holds its directory's, and counts among the inputs only when it says more
    // than how the layout is made.
    let mut header: Option<String> = header_at.map(str::to_string);
    let mut plans: Vec<Option<LoadPlan>> = Vec::new();
    for (i, input) in inputs.iter().enumerate() {
        if is_root[i] {
            plans.push(None); // consumed as the description of the layout
            if !layout::root_header(input.bytes).is_empty() {
                match &header {
                    Some(first) => out.push(SetDiagnostic {
                        input: i,
                        diagnostic: duplicate_record(
                            LineIndex::new(input.bytes, 0).span(0, 0),
                            first,
                        ),
                    }),
                    None => header = Some(format!("{}:1:1", input.name)),
                }
            }
            continue;
        }
        let mut s = settings.clone();
        s.file_name = Some(input.name.to_string());
        match read::read_lowered(input.bytes, &s) {
            Ok((plan, low)) => {
                if let Some(span) = record_span(input.bytes, &low) {
                    let here = format!("{}:{}:{}", input.name, span.line, span.column);
                    let first = match layout_of[i] {
                        Some(li) => Some(format!("{}/{}", layouts[li].dir, layout::ROOT_FILE)),
                        None => header.clone(),
                    };
                    match first {
                        Some(first) => out.push(SetDiagnostic {
                            input: i,
                            diagnostic: duplicate_record(span, &first),
                        }),
                        None => header = Some(here),
                    }
                }
                seen(i, &low);
                plans.push(Some(plan));
            }
            Err(m) => {
                out.extend(m.diagnostics.into_iter().map(|d| SetDiagnostic {
                    input: i,
                    diagnostic: d,
                }));
                plans.push(None);
            }
        }
    }

    // Pass 1: kinds by first appearance, and definitions.
    let mut first: HashMap<String, (bool, Place)> = HashMap::new();
    let mut node_defs: HashMap<String, Place> = HashMap::new();
    let mut rel_defs: HashMap<String, RelDef> = HashMap::new();
    let push = |out: &mut Vec<SetDiagnostic>, input: usize, d: Diagnostic| {
        out.push(SetDiagnostic {
            input,
            diagnostic: d,
        })
    };
    for (i, plan) in plans.iter().enumerate() {
        let Some(plan) = plan else { continue };
        for n in &plan.nodes {
            let Some(key) = &n.key else { continue };
            let place = Place {
                input: i,
                span: n.span,
            };
            match first.get(key) {
                Some((true, f)) if f.input != i => {
                    push(
                        &mut out,
                        i,
                        Diagnostic::error(
                            code::ID_KIND_CONFLICT,
                            n.span,
                            format!(
                                "`{key}` was first used as a relationship, at {}, and cannot be \
                                 used as a node",
                                at(inputs, *f)
                            ),
                        ),
                    );
                    continue;
                }
                None => {
                    first.insert(key.clone(), (false, place));
                }
                _ => {}
            }
            if n.defined {
                match node_defs.get(key) {
                    Some(d) if d.input != i => push(
                        &mut out,
                        i,
                        Diagnostic::error(
                            code::ID_DUPLICATE_DEFINITION,
                            n.span,
                            format!(
                                "the node `{key}` is already defined at {}; define it once and \
                                 refer to it elsewhere as `({key})`",
                                at(inputs, *d)
                            ),
                        ),
                    ),
                    Some(_) => {}
                    None => {
                        node_defs.insert(key.clone(), place);
                    }
                }
            }
        }
        for r in &plan.rels {
            let Some(key) = &r.key else { continue };
            let place = Place {
                input: i,
                span: r.span,
            };
            match first.get(key) {
                Some((false, f)) if f.input != i => {
                    push(
                        &mut out,
                        i,
                        Diagnostic::error(
                            code::ID_KIND_CONFLICT,
                            r.span,
                            format!(
                                "`{key}` was first used as a node, at {}, and cannot be used as \
                                 a relationship",
                                at(inputs, *f)
                            ),
                        ),
                    );
                    continue;
                }
                None => {
                    first.insert(key.clone(), (true, place));
                }
                _ => {}
            }
            if r.defined {
                match rel_defs.get(key) {
                    Some(d) if d.place.input != i => push(
                        &mut out,
                        i,
                        Diagnostic::error(
                            code::ID_DUPLICATE_DEFINITION,
                            r.span,
                            format!(
                                "the relationship `{key}` is already defined at {}; define it \
                                 once and refer to it elsewhere as `[{key}]`",
                                at(inputs, d.place)
                            ),
                        ),
                    ),
                    Some(_) => {}
                    None => {
                        let (start, end) = endpoint_keys(plan, r);
                        rel_defs.insert(key.clone(), RelDef { place, start, end });
                    }
                }
            }
        }
    }

    // Pass 2: references, anonymous elements, and what each input reported on its own.
    for (i, plan) in plans.iter().enumerate() {
        let Some(plan) = plan else { continue };
        for d in &plan.diagnostics {
            // Only a load cannot keep a text tag (ADR-025 section 2.3).
            if d.code == code::VALUE_TAG_DROPPED {
                continue;
            }
            if d.code == code::ID_REL_NEVER_DEFINED {
                if let Some(key) = never_defined_key(&d.message) {
                    if rel_defs.contains_key(key) {
                        continue; // defined in another input
                    }
                }
            }
            push(&mut out, i, d.clone());
        }
        if options.require_ids || layout_of[i].is_some() {
            for d in missing_ids_in(plan) {
                push(&mut out, i, d);
            }
        }
        if let Some(li) = layout_of[i] {
            storage_rules(plan, layouts[li].files, partition_of_file[i], |d| {
                push(&mut out, i, d)
            });
        }
        for n in &plan.nodes {
            let Some(key) = &n.key else { continue };
            if !n.defined && !node_defs.contains_key(key) && !rel_defs.contains_key(key) {
                push(
                    &mut out,
                    i,
                    Diagnostic::error(
                        code::ID_UNDEFINED_REFERENCE,
                        n.span,
                        format!(
                            "`{key}` is referenced but no input defines it; define the \
                             node, or remove the reference (`({key} {{}})` defines a \
                             node with no content)"
                        ),
                    ),
                );
            }
        }
        for r in &plan.rels {
            match &r.key {
                Some(key) if !r.defined && r.annotation.is_none() => {
                    if let Some(def) = rel_defs.get(key) {
                        let (s, e) = endpoint_keys(plan, r);
                        if s.is_none() || e.is_none() || s != def.start || e != def.end {
                            push(
                                &mut out,
                                i,
                                Diagnostic::error(
                                    code::ID_ENDPOINTS_DIFFER,
                                    r.span,
                                    format!(
                                        "this relationship connects different nodes than its \
                                         definition at {}",
                                        at(inputs, def.place)
                                    ),
                                ),
                            );
                        }
                    }
                }
                _ => {}
            }
        }
    }

    out.sort_by_key(|d| {
        (
            d.input,
            d.diagnostic.span.map(|s| s.start).unwrap_or(usize::MAX),
        )
    });
    Ok(SetReport { diagnostics: out })
}

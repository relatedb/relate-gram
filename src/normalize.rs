//! `normalize`: any gram in, the data profile out (ADR-025 section 2.4).
//!
//! The literals the data profile does not accept are rewritten where they stand, so statements,
//! order, layout and comments stay. What is left is checked as data: a construct with no mapping is
//! an error at its position in the input, and nothing is written. There is no database.

use crate::canonical::{self, Document, OutputForm, TextFormat};
use crate::diagnostics::{code, Diagnostic, LineIndex, Span};
use crate::settings::LoadSettings;
use crate::strict::{Input, SetDiagnostic, SetOptions};
use gram_value::Value;
use std::ops::Range;

/// What to write.
#[derive(Clone, Debug, Default)]
pub struct NormalizeOptions {
    /// Rearrange the graph into this format; `None` keeps the input's statements and layout.
    pub format: Option<TextFormat>,
    /// Leave every comment out.
    pub strip_comments: bool,
    /// Read the inputs under the rules for one graph in several files, as several inputs and a
    /// directory are (ADR-020).
    pub join: bool,
    /// The extensions that are on, and the cap on what is reported.
    pub load: LoadSettings,
}

/// The text, and what was reported that did not stop it.
#[derive(Clone, Debug)]
pub struct Normalized {
    pub text: String,
    pub warnings: Vec<SetDiagnostic>,
}

/// Write `inputs` as one text in the data profile. Several inputs are one graph, read in the byte
/// order of their names. `layout_dirs` are the layout directories among them, whose root files
/// contribute only their own header keys. `Err` holds every diagnostic, positions in the inputs.
pub fn normalize(
    inputs: &[Input],
    layout_dirs: &[&str],
    options: &NormalizeOptions,
) -> Result<Normalized, Vec<SetDiagnostic>> {
    let mut order: Vec<usize> = (0..inputs.len()).collect();
    order.sort_by_key(|&i| inputs[i].name.as_bytes());

    let rewritten: Vec<(Vec<u8>, Vec<Edited>)> = inputs.iter().map(|i| rewrite(i.bytes)).collect();
    let texts: Vec<Input> = inputs
        .iter()
        .zip(&rewritten)
        .map(|(input, (bytes, _))| Input {
            name: input.name,
            bytes,
        })
        .collect();

    let one_file = !options.join && inputs.len() == 1 && layout_dirs.is_empty();
    let found: Vec<SetDiagnostic> = if one_file {
        crate::check(texts[0].bytes, &options.load)
            .diagnostics
            .into_iter()
            .map(|diagnostic| SetDiagnostic {
                input: 0,
                diagnostic,
            })
            .collect()
    } else {
        crate::strict::check_set_layouts(&texts, &options.load, &SetOptions::default(), layout_dirs)
            .map_err(|reason| {
                vec![SetDiagnostic {
                    input: 0,
                    diagnostic: Diagnostic::error_without_span(code::CONSTRUCT_UNSUPPORTED, reason),
                }]
            })?
            .diagnostics
    };
    let found: Vec<SetDiagnostic> = found
        .into_iter()
        .map(|mut d| {
            if let Some(span) = d.diagnostic.span {
                d.diagnostic.span =
                    Some(original(inputs[d.input].bytes, &rewritten[d.input].1, span));
            }
            d
        })
        .collect();
    if found.iter().any(|d| d.diagnostic.is_error()) {
        return Err(found);
    }

    let mut parts: Vec<Input> = Vec::new();
    let mut root_record = String::new();
    let mut root_name = "";
    for &i in &order {
        match layout_dirs.iter().find(|dir| is_root(inputs[i].name, dir)) {
            Some(_) => {
                root_record = own_record(texts[i].bytes);
                root_name = inputs[i].name;
            }
            None => parts.push(texts[i]),
        }
    }
    if !root_record.is_empty() {
        parts.insert(
            0,
            Input {
                name: root_name,
                bytes: root_record.as_bytes(),
            },
        );
    }
    let mut out = match parts.as_slice() {
        [one] => one.bytes.to_vec(),
        several => crate::strict::joined_text(several),
    };
    if options.strip_comments {
        out = crate::comments::strip(&out);
    }
    let failed = |reason: String| {
        vec![SetDiagnostic {
            input: 0,
            diagnostic: Diagnostic::error_without_span(code::CONSTRUCT_UNSUPPORTED, reason),
        }]
    };
    let text = String::from_utf8(out).map_err(|e| failed(e.to_string()))?;
    let text = match options.format {
        Some(format) => canonical::text_of(&text, OutputForm::from(format)).map_err(failed)?,
        None => text,
    };
    Ok(Normalized {
        text,
        warnings: found,
    })
}

fn is_root(name: &str, dir: &str) -> bool {
    std::path::Path::new(name) == std::path::Path::new(dir).join(crate::layout::ROOT_FILE)
}

/// The header record of a layout's root file without the keys that describe the layout, written
/// one key to a line; empty when it says nothing else.
fn own_record(root: &[u8]) -> String {
    let Ok(Ok(document)) = std::str::from_utf8(root).map(canonical::from_source) else {
        return String::new();
    };
    let mut record_notes = document.record_notes;
    let mut kept = Vec::new();
    for p in document.record.into_iter().flatten() {
        match p.key.as_str() {
            "files" | "partition" => record_notes.absorb(&p.notes),
            "kind" if p.text == crate::names::string_literal(crate::layout::ROOT_KIND) => {
                record_notes.absorb(&p.notes)
            }
            _ => kept.push(p),
        }
    }
    let mut tail = document.tail;
    if kept.is_empty() {
        record_notes.absorb(&tail);
        tail = record_notes;
        record_notes = Default::default();
    }
    canonical::write(
        &Document {
            record: (!kept.is_empty()).then_some(kept),
            units: Vec::new(),
            record_notes,
            tail,
        },
        OutputForm::Multiline,
    )
}

/// One literal to write differently: where it is, and the text that replaces it.
pub(crate) type Literal = (Range<usize>, String);

/// Every literal of `text` that is a string the data profile does not accept, with its quoted
/// spelling, in source order.
pub(crate) fn literals(text: &str, low: &gram_frame::Lowering) -> Vec<Literal> {
    let mut found: Vec<Literal> = Vec::new();
    let mut add = |kind: &str, span: &Range<usize>| {
        let Some(written) = text.get(span.clone()) else {
            return;
        };
        let content = match kind {
            "symbol" => Some(written.to_string()),
            "string_literal" if written.starts_with('`') => content_of(written),
            _ => None,
        };
        if let Some(content) = content {
            found.push((span.clone(), crate::names::string_literal(&content)));
        }
    };
    for p in low.provenance.props() {
        if p.value_node_kind == "array" {
            for item in &p.array_items {
                add(&item.node_kind, &item.span);
            }
        } else {
            add(&p.value_node_kind, &p.value_span);
        }
    }
    found.sort_by_key(|(r, _)| r.start);
    found.dedup_by_key(|(r, _)| r.start);
    found
}

/// The string a literal stands for, as the reader reads it.
fn content_of(literal: &str) -> Option<String> {
    let low = gram_frame::lower(&format!("(x {{v: {literal}}})"));
    low.frame
        .rows()
        .iter()
        .find_map(|r| match r.props.get("v") {
            Some(Value::String(s)) => Some(s.clone()),
            _ => None,
        })
}

/// A replaced range of the input and the length of what replaced it.
type Edited = (Range<usize>, usize);

/// `source` with its literals rewritten. A file that cannot be read is left alone, for the check to
/// report.
fn rewrite(source: &[u8]) -> (Vec<u8>, Vec<Edited>) {
    let Ok(text) = std::str::from_utf8(source) else {
        return (source.to_vec(), Vec::new());
    };
    let low = gram_frame::lower(text);
    let mut out = String::with_capacity(text.len());
    let mut edited = Vec::new();
    let mut at = 0;
    for (range, replacement) in literals(text, &low) {
        if range.start < at {
            continue;
        }
        out.push_str(&text[at..range.start]);
        out.push_str(&replacement);
        at = range.end;
        edited.push((range, replacement.len()));
    }
    out.push_str(&text[at..]);
    (out.into_bytes(), edited)
}

/// A position in the rewritten text as a position in the input.
fn original(source: &[u8], edited: &[Edited], span: Span) -> Span {
    if edited.is_empty() {
        return span;
    }
    let back = |at: usize| {
        let (mut added, mut removed) = (0usize, 0usize);
        for (range, len) in edited {
            let start = range.start + added - removed;
            if at < start {
                break;
            }
            if at < start + len {
                return range.start;
            }
            added += len;
            removed += range.len();
        }
        at + removed - added
    };
    let body = source
        .strip_prefix(&[0xEF, 0xBB, 0xBF][..])
        .unwrap_or(source);
    let base = source.len() - body.len();
    LineIndex::new(body, base).span(
        back(span.start).saturating_sub(base),
        back(span.end).saturating_sub(base),
    )
}

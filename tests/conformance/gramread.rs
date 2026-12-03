//! Reading a case file, a vocabulary or an `expected.gram` through gram-frame (ADR-016 section 2.5).
//!
//! The runner reads these files as a header record followed by top-level patterns: a node, a
//! relationship (two ends), an annotation (one element) or a path. gram-frame lowers a file to a
//! flat table of rows, with row 0 holding the header record. This module rebuilds the top-level
//! patterns from the table, so that the rules of ADR-015 sections 2.2 and 2.3 are checked on the
//! shape the author wrote:
//!
//! - a row is written at top level when no other row's span holds its span;
//! - a member of a row is written inline when its span lies inside the row's span, and is a
//!   reference (an identifier alone) when it was defined elsewhere;
//! - top-level patterns come in source order, which is the order the rules are checked in.
use gram_frame::{lower, Code, Handle, Lowering, Severity};
use gram_value::Map;
use std::collections::BTreeSet;
use std::ops::Range;

/// What the author wrote for one element: its identifier (empty when anonymous), labels and record.
#[derive(Clone, Debug, PartialEq)]
pub struct Subject {
    pub identity: String,
    pub labels: BTreeSet<String>,
    pub properties: Map,
}

/// A subject and the elements written inside it.
#[derive(Clone, Debug, PartialEq)]
pub struct Pat {
    pub value: Subject,
    pub elements: Vec<Pat>,
}

fn contains(outer: &Range<usize>, inner: &Range<usize>) -> bool {
    outer != inner && outer.start <= inner.start && inner.end <= outer.end
}

/// A reference: the identifier of the row and nothing else.
fn bare(low: &Lowering, h: Handle) -> Pat {
    let row = &low.frame.rows()[h as usize];
    Pat {
        value: Subject {
            identity: row.id.clone().unwrap_or_default(),
            labels: BTreeSet::new(),
            properties: Map::default(),
        },
        elements: Vec::new(),
    }
}

fn build(low: &Lowering, h: Handle, parent: Option<&Range<usize>>) -> Pat {
    let row = &low.frame.rows()[h as usize];
    let span = &low.provenance.rows()[h as usize].span;
    let inline = parent.is_none_or(|p| contains(p, span));
    if !inline {
        return Pat {
            value: Subject {
                identity: row.id.clone().unwrap_or_default(),
                labels: BTreeSet::new(),
                properties: Map::default(),
            },
            elements: Vec::new(),
        };
    }
    Pat {
        value: Subject {
            identity: row.id.clone().unwrap_or_default(),
            labels: row.labels.iter().cloned().collect(),
            properties: row.props.clone(),
        },
        elements: row
            .members
            .iter()
            .map(|m| build(low, *m, Some(span)))
            .collect(),
    }
}

/// The text of a diagnostic that stops a file being read. A second definition of an identifier reads
/// as the rule it breaks in `expected.gram`.
fn message(d: &gram_frame::Diagnostic) -> String {
    match d.code {
        Code::DuplicateDefinition => {
            let id = d.message.split('"').nth(1).unwrap_or("?");
            format!("`{id}` is defined more than once")
        }
        Code::SyntaxError => "syntax error".to_string(),
        _ => d.message.clone(),
    }
}

/// The header record (`None` when the file has none) and the top-level patterns, in source order.
/// A syntax error or another error of gram-frame is the `Err`.
pub fn parse_gram_with_header(text: &str) -> Result<(Option<Map>, Vec<Pat>), String> {
    let low = lower(text);
    let mut errors: Vec<&gram_frame::Diagnostic> = low
        .diagnostics
        .iter()
        .filter(|d| d.severity == Severity::Error)
        .collect();
    errors.sort_by_key(|d| d.span.start);
    if let Some(d) = errors.first() {
        return Err(message(d));
    }
    let rows = low.provenance.rows();
    // A header written as `{}` is still a header: provenance says whether one was written.
    let header = rows[0]
        .record_span
        .is_some()
        .then(|| low.frame.rows()[0].props.clone());
    let mut top: Vec<Handle> = (1..rows.len() as Handle)
        .filter(|i| {
            let span = &rows[*i as usize].span;
            !(1..rows.len()).any(|j| j != *i as usize && contains(&rows[j].span, span))
        })
        .collect();
    top.sort_by_key(|i| (rows[*i as usize].span.start, *i));
    let all: Vec<Range<usize>> = rows.iter().map(|r| r.span.clone()).collect();
    let mut patterns: Vec<(usize, Pat)> = Vec::new();
    for h in &top {
        let row = &rows[*h as usize];
        patterns.push((row.span.start, build(&low, *h, None)));
        // Every other appearance of the identifier written at top level is a pattern of its own (a
        // bare `(a)` before or after the definition), so that "defined once" can be checked.
        for m in row.mentions.iter().filter(|m| **m != row.span) {
            if !all.iter().skip(1).any(|s| contains(s, m)) {
                patterns.push((m.start, bare(&low, *h)));
            }
        }
    }
    patterns.sort_by_key(|(start, _)| *start);
    Ok((header, patterns.into_iter().map(|(_, p)| p).collect()))
}

//! What the fixer reads of a gram file: gram-frame provenance (ADR-016 section 2.3).
//!
//! The input is lowered once; the fixer asks for the arrow around a diagnostic, the strings to
//! respell, the elements of an array, and the span of every multi-line string. Spans count a
//! leading byte order mark, as a diagnostic's do. A file with a syntax error is not returned:
//! nothing is fixed in a malformed file.

use crate::diagnostics::Span;
use crate::normalize::Literal;
use gram_frame::{lower, Arrow, Code, ItemProvenance, Lowering, RowProvenance};
use std::cell::OnceCell;
use std::ops::Range;

/// A lowered, error-free gram file.
pub(crate) struct Reading {
    text: String,
    low: Lowering,
    /// The arrow token of each relationship row, by start: arrows do not overlap.
    arrows: Vec<(Range<usize>, usize)>,
    /// The tag of each tagged string, found on the first need, by the start of its string.
    literals: OnceCell<Vec<Literal>>,
    /// Each array value (of a property or of a map entry), found on the first need.
    arrays: OnceCell<Vec<(Range<usize>, ArrayAt)>>,
}

/// Where an array's elements are listed in the provenance.
#[derive(Clone, Copy)]
enum ArrayAt {
    Prop(usize),
    Entry(usize, usize),
}

/// Lower `input`, or `None` if it is not valid UTF-8 or has a syntax error.
pub(crate) fn parse(input: &[u8]) -> Option<Reading> {
    let text = std::str::from_utf8(input).ok()?.to_string();
    let low = lower(&text);
    if low
        .diagnostics
        .iter()
        .any(|d| matches!(d.code, Code::SyntaxError | Code::MissingToken))
    {
        return None;
    }
    let mut arrows: Vec<(Range<usize>, usize)> = low
        .provenance
        .rows()
        .iter()
        .enumerate()
        .filter_map(|(i, r)| r.arrow.as_ref().map(|a| (a.span.clone(), i)))
        .collect();
    arrows.sort_by_key(|(r, _)| r.start);
    Some(Reading {
        text,
        low,
        arrows,
        literals: OnceCell::new(),
        arrays: OnceCell::new(),
    })
}

fn holds(range: &Range<usize>, span: &Span) -> bool {
    range.start <= span.start && span.end <= range.end
}

/// The entry of `sorted` (by start, not overlapping) whose range holds `span`.
fn find<'a, T>(sorted: &'a [(Range<usize>, T)], span: &Span) -> Option<&'a T> {
    let after = sorted.partition_point(|(r, _)| r.start <= span.start);
    let (range, value) = sorted.get(after.checked_sub(1)?)?;
    holds(range, span).then_some(value)
}

impl Reading {
    /// The text, with any byte order mark.
    pub(crate) fn source(&self) -> &str {
        &self.text
    }

    /// The span of every multi-line string, wherever it is written.
    pub(crate) fn string_spans(&self) -> &[Range<usize>] {
        self.low.provenance.string_spans()
    }

    /// The relationship row, and its arrow, around a diagnostic's span.
    pub(crate) fn arrow_at(&self, span: &Span) -> Option<(&RowProvenance, &Arrow)> {
        let row = &self.low.provenance.rows()[*find(&self.arrows, span)?];
        Some((row, row.arrow.as_ref()?))
    }

    /// The string literals the data profile does not accept, with their quoted spellings.
    pub(crate) fn literals(&self) -> &[Literal] {
        self.literals
            .get_or_init(|| crate::normalize::literals(&self.text, &self.low))
    }

    /// The scalar elements of the array around a diagnostic's span.
    pub(crate) fn array_at(&self, span: &Span) -> Option<&[ItemProvenance]> {
        let arrays = self.arrays.get_or_init(|| {
            let mut found: Vec<(Range<usize>, ArrayAt)> = Vec::new();
            for (i, p) in self.low.provenance.props().iter().enumerate() {
                if p.value_node_kind == "array" {
                    found.push((p.value_span.clone(), ArrayAt::Prop(i)));
                }
                for (j, e) in p.map_entries.iter().enumerate() {
                    if e.value_node_kind == "array" {
                        found.push((e.value_span.clone(), ArrayAt::Entry(i, j)));
                    }
                }
            }
            found.sort_by_key(|(r, _)| r.start);
            found
        });
        let props = self.low.provenance.props();
        Some(match *find(arrays, span)? {
            ArrayAt::Prop(i) => &props[i].array_items,
            ArrayAt::Entry(i, j) => &props[i].map_entries[j].array_items,
        })
    }
}

//! Pattern text (ADR-026 section 2.2): each statement is one node, or one relationship with its two
//! ends. A statement is read on its own, so that a name in one is not a name in another.

use crate::diagnostics::{code, Diagnostic, LineIndex};
use crate::profile::{self, Lowered, PlannedNode, Source};
use crate::settings::LoadSettings;
use gram_frame::{lower, Code as FrameCode, Direction, Spelling};
use gram_value::Value;
use std::ops::Range;

/// The most patterns of one run.
pub const MAX_PATTERNS: usize = 1_000;
/// The most pattern text of one run, in bytes.
pub const MAX_PATTERN_BYTES: usize = 64 * 1024;

#[derive(Clone, Debug, Default)]
pub(crate) struct NodePattern {
    pub labels: Vec<String>,
    pub props: Vec<(String, Value)>,
}

#[derive(Clone, Debug)]
pub(crate) struct RelPattern {
    pub ty: Option<String>,
    pub props: Vec<(String, Value)>,
    /// Indexes into [`Pattern::nodes`]; equal when one variable names both ends.
    pub start: usize,
    pub end: usize,
    pub directed: bool,
}

/// One pattern: one node, or a relationship with its ends.
#[derive(Clone, Debug)]
pub struct Pattern {
    pub(crate) nodes: Vec<NodePattern>,
    pub(crate) rel: Option<RelPattern>,
}

fn values(props: &[(String, Lowered)]) -> Vec<(String, Value)> {
    props
        .iter()
        .map(|(k, v)| (k.clone(), v.value.clone()))
        .collect()
}

fn node_pattern(n: &PlannedNode) -> NodePattern {
    NodePattern {
        labels: n.labels.clone(),
        props: values(&n.props),
    }
}

/// Move past blanks and comments. A comment that is not closed is not passed.
fn skip_trivia(text: &str, mut at: usize) -> usize {
    loop {
        let rest = &text[at..];
        let trimmed = rest.trim_start();
        at += rest.len() - trimmed.len();
        if trimmed.starts_with("//") {
            at += trimmed.find('\n').map_or(trimmed.len(), |n| n + 1);
        } else if let Some(comment) = trimmed.strip_prefix("/**") {
            let Some(n) = comment.find("*/") else {
                return at;
            };
            at += n + 5;
        } else {
            return at;
        }
    }
}

/// The byte after the quoted or fenced text that starts at `at`.
fn after_quoted(text: &str, at: usize) -> usize {
    let b = text.as_bytes();
    if text[at..].starts_with("```") {
        return text[at + 3..]
            .find("```")
            .map_or(text.len(), |n| at + n + 6);
    }
    let quote = b[at];
    let mut i = at + 1;
    while i < b.len() && b[i] != quote {
        i += if b[i] == b'\\' { 2 } else { 1 };
    }
    (i + 1).min(b.len())
}

/// The end of the statement that starts with the `(` at `at`: after the `)` of its last node.
fn statement_end(text: &str, at: usize) -> usize {
    let b = text.as_bytes();
    let mut i = at;
    let mut depth = 0usize;
    while i < b.len() {
        match b[i] {
            b'"' | b'\'' | b'`' => {
                i = after_quoted(text, i);
                continue;
            }
            b'/' if text[i..].starts_with("//") || text[i..].starts_with("/**") => {
                let next = skip_trivia(text, i);
                i = if next == i { text.len() } else { next };
                continue;
            }
            b'(' | b'[' | b'{' => depth += 1,
            b']' | b'}' => depth = depth.saturating_sub(1),
            b')' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    let next = skip_trivia(text, i + 1);
                    if !text[next..].starts_with(['-', '<', '=', '~']) {
                        return i + 1;
                    }
                }
            }
            _ => {}
        }
        i += 1;
    }
    text.len()
}

fn pattern_error(index: &LineIndex, at: Range<usize>, message: &str) -> Diagnostic {
    Diagnostic::error(code::MATCH_PATTERN, index.span(at.start, at.end), message)
}

/// The patterns of one pattern text. An error has its position in `text`.
pub fn parse_patterns(text: &str) -> Result<Vec<Pattern>, Vec<Diagnostic>> {
    let index = LineIndex::new(text.as_bytes(), 0);
    let mut found = Vec::new();
    let mut at = skip_trivia(text, 0);
    while at < text.len() {
        let first = text[at..].chars().next().unwrap_or(' ');
        if first != '(' {
            let what = match first {
                '/' if text[at..].starts_with("/**") => "a comment is not closed",
                '{' => "a header record is not a pattern",
                '[' => "a bracket pattern is not supported in a pattern",
                '@' => "an annotation is not supported in a pattern",
                _ => "a pattern is a node `(...)`, or a relationship with its two end nodes",
            };
            return Err(vec![pattern_error(&index, at..at + first.len_utf8(), what)]);
        }
        let end = statement_end(text, at);
        if found.len() == MAX_PATTERNS {
            let what = format!("more than {MAX_PATTERNS} patterns");
            return Err(vec![pattern_error(&index, at..at + 1, &what)]);
        }
        found.push(read(text, at..end, &index)?);
        at = skip_trivia(text, end);
    }
    Ok(found)
}

/// One statement of `text`, read as data is and held as a pattern.
fn read(text: &str, at: Range<usize>, index: &LineIndex) -> Result<Pattern, Vec<Diagnostic>> {
    let statement = &text[at.clone()];
    let low = lower(statement);
    // Positions in the statement are moved to their place in the whole text.
    let moved = |mut d: Diagnostic| {
        let place = |s: crate::diagnostics::Span| index.span(at.start + s.start, at.start + s.end);
        d.span = d.span.map(place);
        for (_, s) in &mut d.related {
            *s = place(*s);
        }
        d
    };
    let own = LineIndex::new(statement.as_bytes(), 0);
    let syntax: Vec<Diagnostic> = low
        .diagnostics
        .iter()
        .filter(|d| matches!(d.code, FrameCode::SyntaxError | FrameCode::MissingToken))
        .map(|d| {
            Diagnostic::error(
                code::PARSE_ERROR,
                own.span(d.span.start, d.span.end),
                "syntax error",
            )
        })
        .map(moved)
        .collect();
    if !syntax.is_empty() {
        return Err(syntax);
    }
    let src = Source {
        text: statement,
        index: &own,
        base: 0,
    };
    let plan = profile::build_pattern(&low, &src, &LoadSettings::default());
    if plan.has_errors() {
        return Err(plan
            .diagnostics
            .into_iter()
            .filter(Diagnostic::is_error)
            .map(moved)
            .collect());
    }
    let arrows: Vec<Direction> = low
        .provenance
        .rows()
        .iter()
        .filter(|r| r.spelling == Spelling::Arrow)
        .filter_map(|r| r.arrow.as_ref().map(|a| a.direction))
        .collect();
    let whole = || {
        vec![pattern_error(
            index,
            at.clone(),
            "a pattern is one node, or one relationship with its two end nodes",
        )]
    };
    let rel = match (arrows.as_slice(), plan.rels.as_slice()) {
        ([], []) if plan.nodes.len() == 1 => None,
        ([direction], [r]) => Some(RelPattern {
            ty: r.rel_type.clone(),
            props: values(&r.props),
            start: r.start,
            end: r.end,
            directed: *direction != Direction::Undirected,
        }),
        _ => return Err(whole()),
    };
    Ok(Pattern {
        nodes: plan.nodes.iter().map(node_pattern).collect(),
        rel,
    })
}

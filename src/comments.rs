//! Comments of a gram file, and where each belongs (ADR-021 section 2.7).
//!
//! gram-frame's provenance says where every comment and element is written. Each comment is given to
//! one of the patterns a writer moves (the header record, a node, an arrow), or to a property of
//! one. `canonical.rs` then matches the patterns to the elements, by the byte where each pattern
//! starts.

use gram_frame::{Provenance, Spelling};
use std::ops::Range;

/// Comments that travel with a part of a graph. Any two are equal: comments play no part in
/// whether two graphs are equal.
#[derive(Clone, Debug, Default)]
pub(crate) struct Notes(pub Vec<String>);

impl PartialEq for Notes {
    fn eq(&self, _: &Notes) -> bool {
        true
    }
}
impl Eq for Notes {}

impl Notes {
    /// Add the comments of `other`, an identical comment once.
    pub fn absorb(&mut self, other: &Notes) {
        let had = self.0.clone();
        for note in &other.0 {
            let held = had.iter().filter(|n| *n == note).count();
            let wanted = other.0.iter().filter(|n| *n == note).count();
            let now = self.0.iter().filter(|n| *n == note).count();
            if now < held.max(wanted) {
                self.0.push(note.clone());
            }
        }
    }
}

/// Where a comment belongs. A pattern is named by its index in [`Scan::patterns`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Target {
    /// The pattern itself.
    Element(usize),
    /// A property of the pattern's record.
    Property(usize, String),
    /// On lines of its own before the pattern.
    Before(usize),
    /// At the end of a line, after the pattern.
    After(usize),
    /// After the last element.
    Tail,
}

/// One pattern: where it starts, and the statement it is part of.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Pattern {
    pub start: usize,
    pub statement: usize,
    /// The row of the relationship this arrow writes again.
    pub restates: Option<usize>,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Scan {
    pub patterns: Vec<Pattern>,
    pub comments: Vec<(Target, String)>,
}

/// A comment's text as it is written again: line ends are `\n`, and no line ends in a blank.
fn trimmed(comment: &str) -> String {
    comment
        .split('\n')
        .map(|l| l.trim_end_matches([' ', '\t', '\r']))
        .collect::<Vec<_>>()
        .join("\n")
}

/// The patterns of a document, in source order, each with its byte range.
fn patterns(provenance: &Provenance) -> Vec<(Range<usize>, Pattern)> {
    let rows = provenance.rows();
    let mut nodes: Vec<Range<usize>> = Vec::new();
    let mut arrows: Vec<(Range<usize>, Option<usize>)> = Vec::new();
    // A relationship written again is listed as a whole hop: its arrow lies between the nodes.
    let mut restated: Vec<(Range<usize>, usize)> = Vec::new();
    for (h, row) in rows.iter().enumerate().skip(1) {
        match row.spelling {
            Spelling::Arrow => {
                arrows.extend(row.arrow.as_ref().map(|a| (a.span.clone(), None)));
                let again = row.mentions.iter().filter(|m| **m != row.span);
                restated.extend(again.map(|m| (m.clone(), h)));
            }
            Spelling::Node | Spelling::BareReference if !row.mentions.is_empty() => {
                nodes.extend(row.mentions.iter().cloned())
            }
            Spelling::Node | Spelling::BareReference => nodes.push(row.span.clone()),
            // A `path` row spans a whole chain, whose nodes and arrows have rows of their own.
            _ => {}
        }
    }
    nodes.sort_by_key(|n| n.start);
    nodes.dedup();
    for (hop, row) in restated {
        let from = nodes.partition_point(|n| n.start < hop.start);
        let inside: Vec<&Range<usize>> = nodes[from..]
            .iter()
            .take_while(|n| n.end <= hop.end)
            .collect();
        arrows.extend(inside.windows(2).map(|w| (w[0].end..w[1].start, Some(row))));
    }
    let header = rows.first().and_then(|r| r.record_span.clone());
    let mut all: Vec<(Range<usize>, bool, Option<usize>)> = header
        .into_iter()
        .chain(nodes)
        .map(|r| (r, false, None))
        .chain(arrows.into_iter().map(|(r, row)| (r, true, row)))
        .collect();
    all.sort_by_key(|p| p.0.start);
    // A node after an arrow, and an arrow after a node, continue the statement.
    let mut statement = 0;
    let mut after_arrow = false;
    all.into_iter()
        .map(|(range, arrow, restates)| {
            if !arrow && !after_arrow {
                statement += 1;
            }
            after_arrow = arrow;
            let pattern = Pattern {
                start: range.start,
                statement,
                restates,
            };
            (range, pattern)
        })
        .collect()
}

/// The text with every comment blanked, its line ends kept.
fn masked(text: &str, comments: &[Range<usize>]) -> Vec<u8> {
    let mut out = text.as_bytes().to_vec();
    for c in comments {
        for b in &mut out[c.clone()] {
            if *b != b'\n' {
                *b = b' ';
            }
        }
    }
    out
}

/// One property as it is written: its key and the bytes from the key to the end of the value.
struct Entry<'a> {
    key: &'a str,
    range: Range<usize>,
}

/// The property a comment inside `pattern` belongs to, or none when it belongs to the element.
fn property_of<'a>(
    code: &[u8],
    pattern: &Range<usize>,
    entries: &[Entry<'a>],
    at: usize,
    own_line: bool,
) -> Option<&'a str> {
    let first = entries.first()?;
    let last = entries.last()?;
    // Only commas and blanks separate the record's braces from its entries.
    let open = code[pattern.start..first.range.start]
        .iter()
        .rposition(|&c| c == b'{')
        .map(|i| pattern.start + i)?;
    let close = code[last.range.end..pattern.end]
        .iter()
        .position(|&c| c == b'}')
        .map(|i| last.range.end + i)?;
    if at < open || at > close {
        return None;
    }
    let next = entries.partition_point(|e| e.range.start <= at);
    let before = next.checked_sub(1).map(|i| &entries[i]);
    match before {
        Some(e) if !own_line || at < e.range.end => Some(e.key),
        _ if own_line => entries.get(next).map(|e| e.key),
        _ => None,
    }
}

/// The patterns of `text` and where each of its comments belongs.
pub(crate) fn scan(text: &str, provenance: &Provenance) -> Scan {
    let comments = provenance.comment_spans();
    let mut scan = Scan::default();
    if comments.is_empty() {
        return scan;
    }
    let all = patterns(provenance);
    scan.patterns = all.iter().map(|(_, pattern)| *pattern).collect();
    let mut entries: Vec<Entry> = provenance
        .props()
        .iter()
        .map(|p| Entry {
            key: &p.key,
            range: p.key_span.start..p.value_span.end,
        })
        .collect();
    entries.sort_by_key(|e| e.range.start);
    let code = masked(text, comments);
    // The end of the last text before the comment and whether a line ends after it, both carried
    // forward so that a long run of comments is read once.
    let (mut written, mut newline, mut last) = (0, false, 0);
    for c in comments {
        let between = code[last..c.start].trim_ascii_end().len();
        if between > 0 {
            written = last + between;
            newline = text[written..c.start].contains('\n');
        } else {
            newline |= text[last..c.start].contains('\n');
        }
        last = c.start;
        let own_line = written == 0 || newline;
        // The first pattern that starts after the comment, and the one before it.
        let next = all.partition_point(|p| p.0.start <= c.start);
        let previous = next.checked_sub(1);
        let target = match previous.filter(|&i| c.start < all[i].0.end) {
            Some(i) => {
                let range = &all[i].0;
                let from = entries.partition_point(|e| e.range.start < range.start);
                let to = entries.partition_point(|e| e.range.start < range.end);
                match property_of(&code, range, &entries[from..to], c.start, own_line) {
                    Some(key) => Target::Property(i, key.to_string()),
                    None => Target::Element(i),
                }
            }
            None => match previous {
                Some(i) if !own_line => Target::After(i),
                _ if next < all.len() => Target::Before(next),
                _ => Target::Tail,
            },
        };
        scan.comments.push((target, trimmed(&text[c.clone()])));
    }
    scan
}

/// The end of the comments written after `at` on its line, or `at` when there are none.
pub(crate) fn line_end(text: &str, at: usize) -> usize {
    let lowering = gram_frame::lower(text);
    let mut end = at;
    for c in lowering.provenance.comment_spans() {
        if c.start >= end && text[end..c.start].trim_matches([' ', '\t']).is_empty() {
            end = c.end;
        }
    }
    end
}

/// The bytes of the comments that follow everything else in `text`, from the first of them.
pub(crate) fn tail_start(text: &str) -> usize {
    let comments = gram_frame::lower(text).provenance.comment_spans().to_vec();
    let code = masked(text, &comments);
    let end = code.trim_ascii_end().len();
    // A comment on the line of the last element stays with it.
    comments
        .iter()
        .find(|c| c.start >= end && (end == 0 || text[end..c.start].contains('\n')))
        .map_or(text.len(), |c| c.start)
}

/// `source` without its comments (ADR-025 section 2.4): a line that held only comments goes with
/// them, as do the blanks before a comment that follows something.
pub(crate) fn strip(source: &[u8]) -> Vec<u8> {
    let Ok(text) = std::str::from_utf8(source) else {
        return source.to_vec();
    };
    let comments = gram_frame::lower(text).provenance.comment_spans().to_vec();
    if comments.is_empty() {
        return source.to_vec();
    }
    let code = masked(text, &comments);
    let mut out = String::with_capacity(text.len());
    let mut at = 0;
    let mut i = 0;
    while at < text.len() {
        // A run of lines that no comment crosses out of: one line, or the lines of a block.
        let mut end = text[at..].find('\n').map_or(text.len(), |n| at + n + 1);
        let first = i;
        while i < comments.len() && comments[i].start < end {
            if comments[i].end > end {
                let from = comments[i].end;
                end = text[from..].find('\n').map_or(text.len(), |n| from + n + 1);
            }
            i += 1;
        }
        let here = &comments[first..i];
        if here.is_empty() {
            out.push_str(&text[at..end]);
        } else if !code[at..end].trim_ascii().is_empty() {
            let mut from = at;
            for c in here {
                let before = &text[from..c.start];
                let kept = before.trim_end_matches([' ', '\t']);
                out.push_str(kept);
                from = c.end.min(end);
                let rest = text[from..end].trim_start_matches([' ', '\t']);
                // What is on both sides of a comment stays apart.
                if !rest.is_empty() && !rest.starts_with(['\n', '\r']) && !kept.is_empty() {
                    out.push_str(if before.len() == kept.len() {
                        " "
                    } else {
                        &before[kept.len()..]
                    });
                }
            }
            out.push_str(text[from..end].trim_start_matches([' ', '\t']));
        }
        at = end;
    }
    out.into_bytes()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn comments_of(text: &str) -> Vec<(Target, String)> {
        scan(text, &gram_frame::lower(text).provenance).comments
    }

    fn targets(text: &str) -> Vec<Target> {
        comments_of(text).into_iter().map(|c| c.0).collect()
    }

    #[test]
    fn comment_marks_inside_strings_are_not_comments() {
        let text = "(a {u: \"http://x\", v: `/** y */`, w: ```\n// z\n```})";
        assert!(comments_of(text).is_empty());
    }

    #[test]
    fn a_comment_belongs_to_the_text_next_to_it() {
        let p = |i, k: &str| Target::Property(i, k.to_string());
        assert_eq!(
            targets("// a\n(x) // b\n// c\n"),
            vec![Target::Before(0), Target::After(0), Target::Tail]
        );
        assert_eq!(
            targets("(x { // a\n // b\n k: 1, // c\n l: [1, // d\n 2], // e\n // f\n}) // g\n"),
            vec![
                Target::Element(0),
                p(0, "k"),
                p(0, "k"),
                p(0, "l"),
                p(0, "l"),
                Target::Element(0),
                Target::After(0),
            ]
        );
    }

    #[test]
    fn a_comment_before_a_chain_goes_to_its_first_arrow() {
        // gram-frame also lists the chain as a whole, which is not a pattern.
        let text = "// a\n(x)-[:R]->(y)<-[:S]-(z)\n";
        assert_eq!(
            scan(text, &gram_frame::lower(text).provenance)
                .patterns
                .len(),
            5
        );
    }

    #[test]
    fn line_end_takes_the_comments_on_the_line() {
        let text = "{k: 1} /** a */ // b\n// c\n(x)\n";
        assert_eq!(&text[line_end(text, 6)..], "\n// c\n(x)\n");
        assert_eq!(line_end("{k: 1}\n// c\n", 6), 6);
    }

    #[test]
    fn tail_start_leaves_a_trailing_comment_in_place() {
        let text = "(x) // a\n// b\n";
        assert_eq!(&text[tail_start(text)..], "// b\n");
    }
}

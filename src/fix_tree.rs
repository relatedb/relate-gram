//! The syntax tree the fixer edits (ADR-016 section 2.3): `fix.rs` stays on the
//! `tree-sitter-gram` tree in stage 1 and reads it through this module.
//!
//! The input is read as bytes; a leading byte order mark is skipped, and `base` is
//! its length, so that a span from a diagnostic can be mapped to a node. A tree with
//! any ERROR or MISSING node, or input that is not valid UTF-8, is not returned:
//! nothing is fixed in a malformed file.

use crate::diagnostics::Span;
use tree_sitter::{Node, Parser, Tree};

const BOM: &[u8] = &[0xEF, 0xBB, 0xBF];

/// A parsed, error-free gram file.
pub(crate) struct Syntax {
    text: String,
    tree: Tree,
    /// The length of a skipped byte order mark: spans and edit ranges count it.
    base: usize,
}

impl Syntax {
    pub(crate) fn root(&self) -> Node<'_> {
        self.tree.root_node()
    }

    /// The source text of a node.
    pub(crate) fn text(&self, node: Node<'_>) -> &str {
        &self.text[node.byte_range()]
    }

    /// The whole text after any byte order mark.
    pub(crate) fn source(&self) -> &str {
        &self.text
    }

    /// The length of the byte order mark that was skipped before parsing, or 0.
    pub(crate) fn base(&self) -> usize {
        self.base
    }

    /// The smallest node that covers `span`.
    pub(crate) fn node_at(&self, span: &Span) -> Option<Node<'_>> {
        let start = span.start.checked_sub(self.base)?;
        let end = span.end.checked_sub(self.base)?;
        self.tree.root_node().descendant_for_byte_range(start, end)
    }
}

/// Parse `input`, or `None` if it is not valid UTF-8 or the tree has an error.
pub(crate) fn parse(input: &[u8]) -> Option<Syntax> {
    let (body, base) = match input.strip_prefix(BOM) {
        Some(rest) => (rest, BOM.len()),
        None => (input, 0),
    };
    let text = std::str::from_utf8(body).ok()?.to_string();
    let mut parser = Parser::new();
    parser
        .set_language(&tree_sitter_gram::LANGUAGE.into())
        .expect("the tree-sitter-gram grammar matches the tree-sitter version");
    let tree = parser.parse(&text, None)?;
    if tree.root_node().has_error() {
        return None;
    }
    Some(Syntax { text, tree, base })
}

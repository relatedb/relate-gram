# gram-frame ask: the span of every comment

Filed 2026-12-31 as https://github.com/gram-data/gram-frame/issues/29. It comes from comment preservation (ADR-021 section 2.7). Shipped in gram-frame 0.1.11 as `Provenance::comment_spans`, which relate-gram now uses.

**Title:** Provenance does not list the comments of a document

## What a consumer needs

A tool that rewrites gram text (relate-gram's `normalize --format multiline`, `sum`, `merge`, `part`, `identify` and `fix`) has to carry each comment to the output, next to the text it was written beside. For that it needs to know where every comment is.

```gram
// the people
(ada:Person {
  born: 1815, // in London
  name: "Ada // not a comment"
})
```

`tree-sitter-gram` parses both comments as `comment` nodes. gram-frame 0.1.10 (the latest release) lowers the document without them: "the header record, comments and error nodes produce no rows", and `Provenance` has a span for a doc comment (`/** ... */`, `RowProvenance::doc_comment`) and none for a line comment (`//`). The Python and npm bindings carry the same provenance.

The consumer is left to find comments itself, which means telling a `//` in a comment from a `//` in a string or a fenced block. relate-gram does that with a tokenizer of its own, written once each in Rust, Python and TypeScript.

## The ask

`Provenance::comment_spans`: the byte range of every `comment` and `doc_comment` node in the document, in source order, in the Rust crate and both bindings.

Which element a comment belongs to stays the consumer's decision.

## Test cases

- The example above: two ranges, and none for the `//` inside the string.
- A `//` inside a fenced string: no range.
- A comment before the header record, inside it, and after the last element.
- A comment between the elements of a path, and between a tag and its string.
- A comment inside an element that `lower` drops with a diagnostic: still listed.
- A doc comment: listed here as well as in `doc_comment`.

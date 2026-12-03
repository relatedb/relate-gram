---
id: SPIKE-008
title: The Fixer over gram-frame Provenance
status: done
rfcs: [RFC-007]
created: 2026-12-02
---

# SPIKE-008: The Fixer over gram-frame Provenance

## 1. Question

RFC-007 7.3 and the open check of ADR-016 2.3: can the fixer (`src/fix.rs`) get the byte positions its 55 fix cases edit at, and the spans of every multi-line string in a file, from gram-frame 0.1.3 provenance, so that it no longer reads the `tree-sitter-gram` tree?

## 2. Method

`scripts/probe.rs` (a throwaway test, not compiled in the crate) lowers sample inputs with `gram_frame::lower` and prints each row's provenance and each property's provenance. The inputs are what the fixer reads: arrows with and without brackets, with and without an identifier, quoted identifiers, fat and wavy arrows, mixed arrays with a comment between elements, tagged strings and fenced strings (``` ```md ```) in a property, an array element, a map entry, the top-level record, an annotation shorthand and a subject pattern. A second group of inputs puts a multi-line string in an element that gram-frame rejects (duplicate key, duplicate definition, invalid value, endpoint conflict). The fixer's reads were taken from `propose` and `annotate`.

## 3. Time-box

Half a day.

## 4. Findings

**Positions the fixes edit at: covered.**

- Arrow fixes (`rel.no-type`, `rel.undirected`, `rel.bidirectional`, `rel.arrow-family`): `RowProvenance.arrow` gives the arrow token span, `brackets` the span of `[...]` (including an empty `[ ]`), `direction` the arrow kind, and `id_span` the identifier inside the brackets, quoted or not. A diagnostic's span is found inside one row's `arrow.span`.
- `construct.double-colon` and `value.octal` edit at the diagnostic's own span; the text is a slice of the source.
- `value.array-mixed`: `array_items` lists each scalar element with its span and node kind (`integer`, `decimal`, `hexadecimal`, `string_literal`, `tagged_string`). Comments between elements are not listed, which is what the fix needs.
- `value.tag`: `tag_span` for a property value, including the fenced form (```md). An array element has `node_kind: tagged_string` and a span but no tag span; the tag is the text before the first backtick, or after the opening fence.

**Multi-line strings: covered in every kept row, not in a dropped one.** Multi-line strings in gram are fenced (a `"` string with a raw newline is a syntax error). Their spans are available from `value_span`, `array_items` and `map_entries` in the top-level record, a node, a relationship, an annotation shorthand and a subject pattern's members. gram-frame drops the whole row of an element it rejects (duplicate key, an invalid value; the second of two duplicate definitions), and its provenance goes with it. A string inside a dropped element has no span. Example:

```
(a {s: ```
text
```, k: 1, k: 2})
```

The `key.duplicate` diagnostic is on the closing-fence line, whose start is inside the string. The annotate step would put its `// relate-gram:` marker there. This is the one case in which provenance is not enough.

## 5. Conclusion

Provenance gives every position the fixes edit at. It misses the strings of dropped elements, so the comment check cannot rest on provenance alone, and ADR-016 2.3's condition holds in part.

Three ways forward:

- **A. Keep the tree walk.** The fixer stays on `tree-sitter`; both grammar dependencies stay in relate-gram's manifest.
- **B. Provenance, plus a small scan for fenced strings.** A lexical scan finds fences outside comments and quoted strings, as `first_mentions` in `src/profile.rs` already does for comments and strings. It covers all strings, kept or dropped, and could replace the provenance lookup for this check. `tree-sitter` and `tree-sitter-gram` leave the library; `tests/corpus.rs` keeps the grammar as a dev-dependency. The scan is relate-gram's own definition of "fenced string", to be tested against the dropped-element cases and the conformance collection.
- **C. Ask gram-frame to keep provenance for dropped rows**, or to list string spans. Correct, but waits on a release.

Decision (2026-12-02): C. A scan (B) would give relate-gram its own definition of a fenced string, to agree with the grammar and to be written again by each other-language implementation (RFC-005); a span list from gram-frame keeps that definition in one place, and gram-frame has taken the earlier asks of this kind. The ask is drafted in `design/notes/2026-12-02-gram-frame-string-spans.md`; ADR-016 2.3 records that the fixer moves after the release that provides it. Until then the fixer keeps its tree walk.

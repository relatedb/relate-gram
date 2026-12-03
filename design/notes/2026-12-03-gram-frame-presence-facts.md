# gram-frame asks: two facts about what the author wrote

The text of two issues filed on the gram-frame repository, [#8](https://github.com/gram-data/gram-frame/issues/8) (every appearance of an identifier) and [#9](https://github.com/gram-data/gram-frame/issues/9) (whether a header record was written). They come from review of relate-gram PR 25 (the conformance runner over gram-frame). gram-frame 0.1.6 added `RowProvenance.mentions` and `record_span`, and the runner uses them.

## What a consumer needs

relate-gram's conformance runner reads `expected.gram` files under two rules that depend on what was written, not on what it means: a node is defined once, and a file holds no header record. gram-frame resolves both away.

1. **Every appearance of an identifier.** `(a)` followed by `(a:N)` lowers to one row for `a` with the span of `(a:N)`. A reader that must hold an author to "a node is written once" cannot see the earlier bare `(a)`. Ask: provenance lists the span of every appearance of a row's identifier (for example `RowProvenance.mentions: Vec<Range<usize>>`), or at least their count.
2. **Whether a header record was written.** `{}` and no record both give an empty header map, and row 0's provenance says only that it spans the text. Ask: row 0 provenance says whether a record was written and where (for example `RowProvenance.record_span: Option<Range<usize>>`, or a flag).

Both are facts of the syntax tree gram-frame already walks. Neither changes the frame.

## Example

```gram
(a)
(a:N)
```

lowers to one row `a` with label `N`, span `4..9`; the bare `(a)` at `0..3` is not recorded. And `{}` followed by `(a:N)` gives row 0 an empty record, the same as `(a:N)` alone.

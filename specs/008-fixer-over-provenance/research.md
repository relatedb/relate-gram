# Research: The Fixer over gram-frame Provenance (Stage 2)

1. **Lookups must not scan.** A first version found the arrow, tag or array around a diagnostic by scanning every row; fixing 10,000 elements (30,000 fixes) took 1.65 s against 0.63 s for the tree walk. The candidate spans of each kind do not overlap, so a start-sorted list with a binary search gives 0.76 s (1.2 times).
2. **Nested arrays are syntax errors**, so `array_items` lists every element of a valid array; the old "any non-scalar element means no fix" rule has no case left.
3. **An array element has no tag span.** The tag is read from the element's own text only when the form is exact: a symbol right before the backtick, or a symbol right after the fence and before the line break. Any other form (a space or a comment between the tag and the string, a comment after a fence tag) is left unfixed and marked, because a looser read cut into a following comment in review (PR 24). gram-frame is asked for an exact span (`design/notes/2026-12-02-gram-frame-array-item-tag-span.md`, not yet filed).
4. **The C compiler stays a build requirement.** `tree-sitter-gram` is compiled as a dependency of `gram-frame`; relate-gram's manifest names it only for tests. SPIKE-008, ADR-016 section 4 and spec 008 say so.
5. **Syntax errors**: `string_spans()` also lists strings in text with a syntax error, but the fixer fixes nothing there and its annotation behavior is kept as before (no strings known).

## Timings

Release mode, `relate-gram fix` of a 10,000-element file with 30,000 fixes (an octal literal, an undirected arrow and a mixed array per element):

| | Tree walk | Provenance |
|---|---|---|
| fix | 0.63 s | 0.76 s |

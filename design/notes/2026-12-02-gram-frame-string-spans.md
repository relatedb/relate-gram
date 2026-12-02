# gram-frame ask: the spans of every multi-line string

A draft issue for the gram-frame repository, to be filed by its owner. It comes from SPIKE-008 (the fixer over gram-frame provenance). Nothing has been filed.

**Title:** Provenance for multi-line strings in elements that lower drops

## What a consumer needs

A tool that edits gram text in place (relate-gram's `fix` command is one) inserts comment lines. A comment line must never start inside a multi-line string, so the tool needs the byte span of every multi-line string in the file. In gram these are the fenced strings (```` ``` ````, with or without a tag such as ```` ```md ````); a `"` string with a raw newline is a syntax error.

gram-frame 0.1.3 provides these spans in provenance for every element a frame keeps: a property value's `value_span`, each array element in `array_items`, each entry of a map in `map_entries`, for nodes, relationships, the top-level record, annotation shorthand and subject-pattern members.

## What is missing

When `lower` rejects an element it drops the whole row, and its provenance goes with it. The strings inside have no span.

```gram
(a {s: ```
text
```, k: 1, k: 2})
```

`gram-frame check` reports `3:12 duplicate-key`, line 3 being the closing-fence line. `gram-frame table` shows only row 0 (the frame row): no node row, no property record for `s`. A tool that puts a comment line above the diagnostic's line puts it at the start of line 3, inside the string. The same happens with `invalid-value`, the second of two `duplicate-definition`s, and `containment-cycle`.

## The ask

Either of these would do; the second is smaller.

1. Keep provenance (row and property records) for dropped rows, marked as dropped.
2. Expose the span of every multi-line string in the document, kept or dropped, for example `Provenance::string_spans()` returning byte ranges (only those that contain a newline need be listed).

A consumer would then take its protected ranges from gram-frame rather than scan the text itself, so the definition of a fenced string stays with the grammar and is shared by every language that follows gram-frame's rules.

## Test cases

- The example above: one range for the fenced string, although the element is dropped.
- A fenced string with a tag (```` ```md ````) in a dropped element.
- The same strings in a kept element, still listed once.
- A comment containing a fence, and a `"` string containing backticks: neither is a multi-line string.

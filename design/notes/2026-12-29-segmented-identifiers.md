# tree-sitter-gram ask: segmented identifiers

The draft of a request to [tree-sitter-gram](https://github.com/gram-data/tree-sitter-gram), the grammar of the gram notation that relate-gram reads, to allow `#`, `~` and `/` in unquoted identifiers. Status: draft, not filed. Written 2026-12-29.

## The request (draft issue text)

**Title:** Allow segmented identifiers (`#`, `~`, `/`) without backticks

Identifiers often have parts, and today the separators that mark them need backticks. An unquoted symbol is `[a-zA-Z_][0-9a-zA-Z_.\-@]*`, so `.`, `-`, `_` and `@` work and these do not:

| Case | Example |
|---|---|
| A path with a fragment, used directly as an identifier | `/docs/page#section` |
| A numbered copy of an identifier | `ada#2` |
| A compound identifier, such as a relationship named after its start node | `ada~k1` |
| A hierarchical name | `team/platform/ada` |

We suggest considering segmented identifiers as a family, so that one rule covers them, and not adding characters one at a time.

Such identifiers can be written today in backticks. The gain is legibility where people read and edit many of them. An identifier that goes into a URL query parameter is encoded and treated as opaque, so encoding is not a concern there.

**One candidate rule**, a path-like symbol with no empty segment:

```
/\/?[a-zA-Z_~][0-9a-zA-Z_.\-@#~]*(\/[0-9a-zA-Z_.\-@#~]+)*/
```

**What a trial showed** (tree-sitter-gram 0.8.0 with only `symbol` changed, 2026-12-29):

- All 235 corpus parses pass.
- `/docs/page#section`, `ada#2`, `ada~k1`, `/~user` and `C#` as a label parse.
- `a//c` still reads as `a` followed by a comment. A simpler rule that allows `/` anywhere reads it as the identifier `a//c`, which silently changes the meaning of a file.
- The price is that a trailing slash (`docs/`) stays a syntax error.
- `42#2` stays an error, since it starts with a digit.

**Questions for the maintainers:**

1. **Identifiers only, or every symbol?** `symbol` is also labels, property keys, tags, annotation keys and unquoted string values. The trial widened all of them: `{path: docs/page}` becomes a valid unquoted string.
2. **`:`** is left out, since it starts a label. A URL with a scheme (`https://...`) therefore stays quoted.
3. **Room for later syntax.** `~` is already part of relationship arrows and `/` of comments, outside symbols; `#` has no use in the grammar today. The trial's corpus pass covers these uses only as far as the corpus does. Is any of the three reserved for something planned?
4. **Compatibility.** A file that uses the new forms bare does not parse with an older grammar.

## What it would mean for relate-gram

Not part of the request.

- **Canonical form (ADR-021).** The writer would spell these identifiers without backticks, so stored files would drift once. Every relationship identifier under the storage profile has a `~`.
- **Storage profile (ADR-023).** `~` is reserved as the relationship separator, and a node identifier that holds one is `id.tilde-in-node`. A path such as `/~user` is valid gram but not valid in storage.
- **`sum` (RFC-009 7.21).** The first renaming strategy to be built is a counter after `#`. It works today in backticks, so nothing waits on this request. An identifier that already holds `#`, such as a path with a fragment, gives `page#section#2`, and the original cannot be recovered by reading it.
- **Readers.** The Rust, Python and TypeScript implementations pin their gram versions and would upgrade together.

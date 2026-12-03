# gram-frame ask: the tag span of a tagged array element

The text of an issue filed on the gram-frame repository as [gram-data/gram-frame#7](https://github.com/gram-data/gram-frame/issues/7). It comes from review of relate-gram PR 24 (the fixer over provenance). Until gram-frame lists the tag span, the fixer reads an array element's tag from the text and leaves unfixed the forms it cannot read exactly.

**Title:** `ItemProvenance` has no tag span for a tagged array element

## What a consumer needs

A tool that removes a tag from a tagged string edits exactly the tag. For a property value, `PropProvenance.tag_span` and `EntryProvenance.tag_span` give it. An element of an array (`ItemProvenance`) has the node kind `tagged_string` and a span, but no tag span, so the tool has to find the tag in the element's text.

That is not reliable. A tag can be followed by a comment before the string (``md// c`` and a newline, then `` `x` ``), a fence tag can be followed by a comment (```` ```md// c ````) or preceded by a space (```` ``` md ````), and the element's span then covers more than the tag and string. Reading the text between delimiters cuts into the comment or leaves the tag unread.

## The ask

Add `tag_span: Option<Range<usize>>` to `ItemProvenance`, as `PropProvenance` and `EntryProvenance` have it: the byte span of the tag name, when the element is a tagged string.

## Test cases

- ``[md`x`]``: the tag is `md`.
- ``[md// c`` newline `` `x`]``: the tag is `md`; the comment is not part of it.
- ```` [```md// c ```` newline `x` newline ```` ```] ````: the tag is `md`.
- ```` [``` md ```` newline `x` newline ```` ```] ````: the tag is `md`.
- An untagged fenced or quoted string: no tag span.

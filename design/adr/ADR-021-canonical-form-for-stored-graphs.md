---
id: ADR-021
title: The Canonical Form for Graphs Kept in Files
status: accepted
rfcs: [RFC-009]
created: 2026-12-23
---

# ADR-021: The Canonical Form for Graphs Kept in Files

> Amended 2026-12-23: the figures of SPIKE-011 below (10 and 11 of 16) were measured with the identifier written as a first `id` property, which fixed the first line of every record. With the identifier in the head of the element, as gram writes it, the implemented form merges 8 of the 16 pairs cleanly (section 4).

> Amended 2026-12-24: tree-sitter-gram 0.8.0 and gram-frame 0.1.10 accept a trailing comma (gram-data/tree-sitter-gram#47), and the form now ends every property line with one (sections 2.1, 2.2 and 3.3). The merge-scenario harness measures 9 of 16 pairs for a single file and 11 of 16 for a layout directory, against 8 and 10 with a comma at the start of a line (section 4). The form had not been released when it changed.

> Amended 2026-12-29: the form this decision calls canonical is named for what it looks like, since it is a chosen default and not the only true spelling.
>
> - `export`, `normalize`, `check` and `fix` take `--format NAME`. The first two names are `multiline`, each property on its own line (the form of this decision), and `lines`, each element on its own line (the stream). `--lines` stays as a shorthand for `--format lines`. `--canonical`, which no release has carried, is removed.
> - The diagnostic `canonical.drift` becomes `format.drift`.
> - In prose, "canonical order" is **identifier order** and "canonical spelling" is **standard spelling**.
> - `check` and `fix` accept both names, so checking and fixing the `lines` format are new.

> Amended 2026-12-31: a correction. The form dropped every comment, which destroys text an author wrote. Comments are kept, under the rules of section 2.7.

> Amended 2027-01-01 by ADR-025: plain strings are written double-quoted, and `format.drift` has no mechanical fix: `fix` no longer takes `--format`, and `normalize --format` writes the text (ADR-025, sections 2.2 and 2.5).

## 1. Context

A graph kept as gram text in git is changed by many writers (tools, people and agents), and git merges by lines. Two writers who change different things in one element still conflict when the text puts both changes on the same line, or on lines that touch. A tool that writes a file in a different style from the one it was read in also changes lines nobody meant to change, and the difference spreads into every diff. Both problems have one remedy: every writer produces the same text for the same graph, laid out so that a small change to the graph is a small change to the text.

Today's export is written for interchange (ADR-002). It writes one element per line, in the order of Relate's internal ids, so any two edits to one element conflict. It writes a node with no labels and no properties as `(n0)`, which the strict check of a stored graph reads as a reference and not a definition (ADR-020). Gram itself reads a bare `(identifier)` as declaring the node, and interchange accepts it; the distinction is the storage profile's.

The evidence for the layout of an element comes from the spikes:

- SPIKE-011 merged 16 scenarios of independent edits in 14 layouts under plain git. One element per line merged 5 cleanly. One property per line with sorted keys merged 10, with the identifier as the first property of the record (the harness of this repository, which writes the identifier in the element's head, measures 8; see section 4). A blank line between properties merged 11, at the price of 45% more lines (638 against 439 for the 80-element test graph). One file per element with one property per line inside merged 15, and with one element per line inside, 11.
- SPIKE-018 simulated 10,000 agents doing scattered work: one property per line left 47 false conflict regions where one element per line left about 1,000.
- With an element on several lines, `grep` returns a property line, not a whole element, and `head` and `split` cut elements in half (SPIKE-011). The files give up that convenience, and line tools use a derived stream (2.6).

The surrounding decisions fix other parts of the text. ADR-022 fixes the order of elements within a file (byte order of the identifier) and says every file of a layout directory (a directory of partition files with a root file) is in the canonical form. Property values are written as ADR-006, ADR-011, ADR-013 and ADR-014 say. RFC-009 asks that nothing derived from the data lives in the edited files (5.4) and that vectors that are the only copy of their information sit last in their element (5.6). The decision below fixes the text of one element and of a file, how a file is checked against it, and where it is used.

## 2. Decision

### 2.1 The text of an element

A node is written as `(identifier:Label:Label {`, its properties, and `})`. A relationship is written as `(source)-[identifier:TYPE {`, its properties, and `}]->(target)`.

- Labels follow the identifier in byte order of their names. A relationship has one type.
- Each property is on its own line, indented by two spaces, and ends with a comma, the last one included.
- Properties are in byte order of the key's text, after unquoting, except for the embeddings of 2.3.
- An element with no properties is written on one line: `(identifier:Label)`, `(identifier {})` or `(source)-[identifier:TYPE]->(target)`. A node with no labels and no properties is written `(identifier {})`, since the storage profile reads `(identifier)` as a reference and not a definition (gram reads it as declaring the node; see ADR-020).
- A value is written as the value writer already writes it (ADR-006, 011, 013, 014); the form changes layout, not value text. A value is always on one line, and the line breaks of a string are `\n` escapes. Long text stays in its property on its own line, however long.
- Identifiers are quoted when they are not symbols (ADR-002).
- The form covers the base profile. Elements that the `annotations` extension adds (ADR-019) are written under the same line and order rules, in the form that extension's export gives them.

```
(ada:Admin:Person {
  age: 36,
  name: Ada,
  tags: [x, y],
})

(ada)-[`ada~k7m2q4x`:KNOWS {
  since: 2001,
}]->(grace)

(grace {})
```

### 2.2 The text of a file

- UTF-8 with no byte-order mark, `\n` line ends, no trailing spaces, no tab characters (a tab inside a string is written `\t`), and one final newline.
- A top-level record, if there is one, comes first. It is written like the properties of an element between `{` and `}` on lines of their own, each ending with a comma, with `kind` first and the other keys in byte order, and a blank line follows it when elements follow. The root file of a layout directory (ADR-022, section 2.2) is a record and nothing else:

```
{
  kind: composite-property-graph,
  files: 4096,
  partition: sha256,
}
```
- Elements follow in the order of ADR-022, section 2.5 (byte order of the identifier, nodes and relationships together), with one blank line between two elements and no other blank line. A file outside a layout directory uses the same order. Elements without an identifier come after those that have one, in byte order of their own canonical text; a layout directory has none, since it requires identifiers. Where an anonymous node is the end of a relationship, as the middle node of `(a)-[:R]->(:N)-[:S]->(b)` is, the node has no identifier to refer to it from a second statement, so the unit written is the whole path, left to right as parsed, with each node and relationship in the form of 2.1 and an anonymous node inline. A path is ordered among the anonymous elements by its canonical text. A relationship whose ends all have identifiers is its own unit, and a longer path through identified nodes is written as separate relationships.
- Comments are kept, placed as section 2.7 says. They are ignored when a file is loaded (ADR-007).

### 2.3 Embeddings last

A property whose value has the `embedding` tag (ADR-014) is written after all the other properties of its element, in byte order of the key among the embeddings. A vector's long line then stays away from the lines that people edit, and sits last in its element as RFC-009 5.6 asks. The declared embedding index and the provenance kept beside a vector (the model and a hash of its source text) are not part of this form.

### 2.4 One writer

One function takes an element in its parsed form (identifier, labels or type, ends, properties) and returns its canonical text, and another takes a file's parsed elements and returns the file's text. The input is the parsed element, whatever produced it:

- `export` builds it from the database.
- The fixer, the drift check and `normalize --canonical` build it from the file's own parse, with no database, so identifiers, the top-level record and anonymous elements stay as written. The parsed element records whether the statement defines the element or only refers to it, as the load plan does (`PlannedNode.defined`). In the storage profile `(a)` is a reference and `(a {})` a definition, and the strict check treats them differently (`id.undefined-reference`, `id.duplicate-definition`), so a reference is written as a reference and a definition as a definition. A standalone reference sorts with the elements by identifier, after any definition of the same identifier, and the ends of a relationship are always references. An element read from a database is always a definition. `normalize --canonical` therefore differs from today's `normalize`, which loads the file into a scratch database and exports it, and so drops the record and comments and gives generated identifiers to anonymous elements.

There is one definition of the form. The text of a graph is the same however the graph was read, and writing it a second time gives the same bytes. The text parses to the graph it was written from.

### 2.5 The drift check

A file is canonical when its text equals the canonical text of its own parse. The check runs on a file that parses; a file with a parse error reports that error and no drift. `check --canonical` reports a file that is not as `canonical.drift`, an error that names the first line that differs and shows the line expected. The option changes what is tested and not which inputs form a graph, so it works on files and on directories alike. When `check` reads a layout directory (ADR-020, section 7) the drift check is one of the storage rules and runs without the option, because ADR-022 requires every file of the directory to be canonical.

`canonical.drift` has a mechanical fix: `relate-gram fix` writes the canonical text, as it writes other fixes (ADR-010). Comments are part of the text written, so they neither cause drift nor are lost in the fix.

### 2.6 Where the form is written, and the stream

- `export --canonical` and `normalize --canonical` write the form. `export --dir` (ADR-022) always writes it.
- The default of `export` to a single file stays the interchange form of ADR-002 until `export --dir` ships (increment 3 of the implementation plan), and then becomes the canonical form. The one-line form, in the order of 2.2, remains available as `--lines` (the stream below).
- A **stream file** for line tools, exchange, pipes and agents writing in bulk is the same elements in the same order with each element on one line and no blank lines. It is made by `normalize --lines` from a file or a directory and by `export --lines` from a database. It is derived, never committed, and `cat` of canonical partition files (files with no record) joined is also valid gram, though not canonical, because no blank line separates the last element of one file from the first of the next. The root file of a layout directory is not such a file: it carries `composite-property-graph`, which is not a graph on its own (ADR-022, section 2.2), and `cat DIR/*.gram` would place it after the partitions. Flattening a whole directory is `normalize --lines DIR`.

### 2.7 Comments

A comment, line (`//`) or documentation (`/** ... */`), belongs to the text next to it and moves with that text. The table below is for writers that lay the text out anew: the multiline form and the stream, and so `sum`, `merge`, `part` and `identify` (ADR-024, ADR-023). A writer that edits a file in place, such as a correction by `fix`, leaves every comment it did not have to touch where it is.

| Where the comment is | Belongs to | Written |
|---|---|---|
| on lines of its own before an element or a path | that element, or the first of the path | on the lines directly above it |
| at the end of the line that opens or closes an element, or on lines of its own after the last property | that element | on the lines directly above it |
| on lines of its own before a property, the first included, or at the end of a property's line | that property | with the property; above the element where the element is on one line |
| before the header record, or inside it | the header record or its key | with it; in the root file when a graph is divided |
| after the last element | the file | at the end of the file; in the root file when a graph is divided |

- A comment's text is kept as written, with two changes: line ends become `\n`, and trailing spaces and tabs are removed. A tab within the text stays, and is the one exception to the rule on tabs in 2.2.
- A line comment that trailed a line moves to a line of its own.
- The blank line between elements comes before an element's comments, never between them and the element.
- When elements are combined, their comments are all kept, in the order of the inputs, and an identical comment once.
- Comments play no part in whether two graphs are equal (ADR-024). Graph equality and text equality differ here: two files can hold equal graphs and different text. The drift check compares a file's text with the text written from that same file, comments included.
- A database has nowhere to keep a comment, so `export` writes none, and an export over existing files replaces their comments.

## 3. Alternatives Considered

3.1. **One element per line, as export writes today.** Rejected: 5 of 16 scenarios merged cleanly in SPIKE-011, and any two edits to one element conflict. A merge driver merges by property in any layout, but hosting services and bare repositories do not run custom drivers (RFC-009, 5.3), so plain git has to merge well on its own. The one-line form remains as the stream of 2.6.

3.2. **A blank line between properties.** Rejected: one more scenario merged cleanly in SPIKE-011 (11 of 16 against 10) for 45% more lines; the layout is not measured on the real implementation.

3.3. **A comma at the start of a line.** Rejected: the first property has none and each later one starts with `, `, so a key added before the first one rewrites that line to give it a comma. A key that sorts first is the common case for a new property, and scenario A2 (two branches setting different properties of one node) conflicts on it. With a comma after every property, a key added anywhere is one new line and touches no other. This was the form of the first writer, chosen while gram rejected a trailing comma ([gram-data/tree-sitter-gram#47](https://github.com/gram-data/tree-sitter-gram/issues/47)); tree-sitter-gram 0.8.0 accepts it.

3.4. **Properties in the order they were set.** Rejected: the order differs between writers, and a new key then lands next to the edited one (SPIKE-011, scenario A2). Sorted keys give a new key the same place on every branch, which removes that conflict; with a comma after every property a key that sorts first no longer touches its neighbour (section 4).

3.5. **Long text and vectors beside the structure, in other files.** Rejected: gram has no way to refer from an element to a file, so the element would no longer be complete in its file, and an edit to a vector and to its text would fall in different files.

3.6. **Wrapping long values at a column.** Rejected: a one-word edit would re-wrap a paragraph, so a small change would not be a small diff.

3.7. **Canonical text without comments.** Rejected: an author's notes would be destroyed by any command that rewrites the file. Placing a comment by the text it sits next to is deterministic (2.7).

3.8. **One file per element.** Not offered: ADR-022 sets out why a layout cannot be one file per element.

## 4. Consequences

- The text is larger and longer. Measured on SPIKE-021's synthetic graph (4,096 partition files): 75.8 bytes per element against 67.3 for one element per line at 100,000 elements, and 76.8 against 68.3 at 1,000,000, so 13% more; after gzip, which git applies, 13.3 against 12.9 and 13.6 against 13.3 bytes per element. Elements take 5.5 lines each. `check --join` over the canonical text took 1.10 s and 150 MB at 100,000 elements and 9.75 s and 1.60 GB at 1,000,000, within 2% of one element per line. Only size and the check were measured on this form. The other figures of SPIKE-021 (line-based merge costs, repartition line counts, growth of git history) were taken on one line per element and are not established for 5.5 lines per element.
- Merge behaviour, measured on the implementation by the merge-scenario harness (`scripts/merge-scenarios/run.sh canonical`): 8 of 16 independent pairs merge cleanly (today's export: 3), and the damage cases B3 and C3 are still caught by `check --join`. SPIKE-011's 10 came from writing the identifier as a first `id` property, which anchored each record's first line; with the identifier in the head, a key that sorts first (A2) rewrites the first line, and that scenario conflicts. The other pairs that conflict are adjacent property lines (A11, C6), insertions at the same place between identifiers (A4, A5, A6, C1) and a rename against an edit (C2). With a comma after every property, A2 merges and nothing else changes: 9 of 16 for a single file, 11 of 16 for a layout directory (4096 or 16 files), and B3 and C3 are still caught. The remaining conflicts do not depend on commas, so 9 and 11 are the ceiling of this layout.
- `grep` on the committed files finds property lines. Line tools use the stream of 2.6.
- A reader of the canonical form needs tree-sitter-gram 0.8.0 or gram-frame 0.1.10 or later; earlier releases reject the trailing comma. The crate and both packages pin gram-frame 0.1.10.
- `gram lint` reports the trailing comma as the warning `trailing-comma`, and `gram lint --strict` exits non-zero on it, with no option to switch that one warning off. The conformance collection's strict lint reads only its `case.gram` and `expected.gram` files, which are not in the canonical form (the canonical expectations are `.txt` files), so it is unaffected; a project that lints its stored graphs with `--strict` must filter that warning from the `--json` output.
- Every rule here is part of the format. A change to any of them makes every existing file drift, so a change is one rewrite of the whole repository, made by the fixer.
- A tool that writes gram must write this form for its files to pass the drift check. The Python and TypeScript packages need the writer of 2.4 and the conformance cases of `export` (ADR-015) for it.
- Two files with the same graph and different comments have different canonical text. In the stream, comment lines mean that not every line is an element.
- The change of the default of `export` alters the output that the demos' `expected.txt` files hold.
- `canonical.drift` gets a row in `docs/supported-gram.md`. Writing a node with no labels and no properties as `(identifier {})` fulfils the consequence recorded in ADR-020.
- The form changed while it was unreleased (it is not in 0.5.0), so the change costs this repository's expected files, fixtures and demos and no stored graph. The writer, the root file text, the canonical conformance cases, the demo outputs and the two merge-scenario expectations are regenerated together.
- Follow-up work: the writer and `--canonical`, `--lines` and the drift check (increment 2 of the implementation plan), the conformance cases, the amendment of ADR-002 when the default changes, and the declared embedding index with the provenance beside a vector (RFC-009, 5.6). The layout cannot be built until this form is accepted.

## 5. Related

- RFCs: RFC-009. Answers its goal G6 and its questions 7.3 (long text stays in its property) and 7.4 (the drift check); 7.3 is settled by the absence of a way to refer from an element to a file, not by a measurement. It settles the canonical-form and stream items of its section 5.8.
- ADR-022 (order of elements; the root file), ADR-020 (the check, empty nodes as definitions), ADR-002 (export, identifier quoting), ADR-006, ADR-011, ADR-013, ADR-014 (value text), ADR-010 (fixes), ADR-015 (conformance), ADR-007 (comments).
- SPIKE-011 (layouts), SPIKE-018 (swarms), SPIKE-021 (size and check time of the canonical text).
- gram-data/tree-sitter-gram#47 (the trailing comma).

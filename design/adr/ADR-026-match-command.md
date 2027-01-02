---
id: ADR-026
title: The match Command
status: accepted
rfcs: [RFC-010]
created: 2027-01-01
---

# ADR-026: The match Command

## 1. Context

A property graph kept as gram text can be edited with ordinary tools but not searched well with them. `grep` finds lines, and a graph is made of elements. The problem demo `demos/16-match-without-tools` pins the failures: an identifier cannot be told from the same text in a string, the multiline form (one property per line) returns properties and no element, relationships come out without their end nodes, and a condition cannot span a relationship and both ends.

Loading the graph into a database answers such questions, but returns rows and not gram, and gives no file or line. The search wanted here works on the files and answers in gram. Anything more complex is a Cypher query against a loaded graph, which is already possible.

Most parts exist. The strict check (`src/strict.rs`) reads files and directories as one graph and plans each into a list of nodes and relationships with typed values (the load plan). The writer (`src/canonical.rs`) holds a file as statements with source positions and comments, their values as text, and writes them in identifier order. Both read gram through the `gram-frame` library, which keeps only the first definition of an identifier. A bad git merge usually leaves two definitions in one file, so the second has to be recovered.

RFC-010 states the goals. This decision settles its open questions 7.1 to 7.8 and 7.12.

## 2. Decision

### 2.1 Command

```
relate-gram match PATTERN INPUT...
relate-gram match [-e PATTERN]... [-f FILE]... [--id ID]... INPUT...
```

When `-e`, `-f` or `--id` is given, every positional argument is an input. An `INPUT` is a file, `-` (at most once) or a directory, as for `check --join`. Patterns and `--id` values are united.

`match` is a command of the Rust crate only. The Python and TypeScript packages do not offer it. It uses no database.

`--extension`, `--node-id-property` and `--relationship-id-property` are usage errors.

### 2.2 Patterns

Pattern text is gram. Each top-level statement is one pattern: one node, or one relationship with its two ends. Text from `-e` or `-f` may hold several, and comments, which are ignored.

Patterns follow the data profile's rules for values and tags (ADR-025), with one addition: the undirected arrow is accepted. A longer path, a header record, an annotation, a bracket pattern, a two-headed arrow and anything left over are usage errors that give the position in the pattern.

A pattern is read whole into a structure before any input is searched. A run takes at most 1,000 patterns and 64 KiB of pattern text.

### 2.3 Matching

Matching is what Cypher's `MATCH` would do with the same pattern. It reads the typed values of the load plan, output is written by the writer, and the two are joined by source position.

- An identifier in a pattern is a variable. `(ada)` matches every node. Within one pattern a repeated variable means the same element, so `(a)-->(a)` matches self-loops. One name used for a node and a relationship is a usage error.
- A node matches when it has every listed label and every listed property with an equal value. A relationship also matches on its type, when given, and on direction, unless the arrow is undirected.
- Each pattern is matched on its own. The result is every element bound at any position of any pattern, and the elements `--id` names, each once.
- `--id ID` selects the node or relationship with that identifier. A relationship brings its end nodes. An identifier that is not found adds nothing.

Values compare as Cypher compares them:

| Pattern value | Stored value | Equal |
|---|---|---|
| integer or float | numerically the same integer or float | yes |
| string | same characters, with or without a text tag (`md`, `sql` and the others) | yes |
| string | a number, boolean or typed value | no |
| typed value (`date`, `point` and the others) | same type and same value | yes |
| array | same length, equal item by item in order | yes |

A bare word, `null` included, is an error in a pattern as in data.

A test compares `match` with Relate: it loads the fixtures, runs the corresponding query with values and names as parameters, and requires the same elements. The rows on typed values and arrays are confirmed by that test, and Relate's behaviour decides where the table and the test disagree.

### 2.4 Output

The default is gram: the matched elements, rewritten by the existing writer, one element per line, in identifier order. `--format multiline` selects the multiline form and `-o FILE` writes to a file. Comments of matched elements are kept. The header record and the comments not attached to an element are left out. No match writes nothing.

A relationship is written with both its end nodes, whole. With `--empty-ends`, a node that is in the result only as the end of a matched relationship is written as a reference with no content, `(ada {})`. A node that a node pattern matches, or that `--id` names, is written whole. An anonymous node follows the same rule and is written `()` when empty. A path through an anonymous node stays joined when both its relationships match.

Locations refer to the source text. These options replace the gram output. At most one is given, and none with `--format` or `--empty-ends`:

| Option | Writes |
|---|---|
| `-n`, `--locations` | one line per matched definition: `file:line:column`, then a tab and the identifier when it has one, escaped as the fields of a mapping file are |
| `-c`, `--count` | the number of matched elements, a duplicated element counted once |
| `-l`, `--files-with-matches` | the input files that hold a matched definition, standard input as `-` |
| `-q`, `--quiet` | nothing |

### 2.5 Input with problems

Inputs are read as one graph, as `check --join` reads them. The layout rules of a directory are not applied.

- **Searched, and reported:** references that nothing defines (`id.undefined-reference`, `id.rel-never-defined`), duplicate definitions (`id.duplicate-definition`), differing end nodes (`id.endpoints-differ`), a second header record (`file.duplicate-record`), and an identifier that names a node in one file and a relationship in another (`id.kind-conflict`).
- **Not searched:** a file with any other error, such as a syntax error, a bare word, or one identifier used as both a node and a relationship within the file (`id.kind-conflict`). It is reported, and the other inputs are searched. Relationships in such a file can be left out of the load plan with no text to re-read (2.6).

An element with several definitions matches when one of them satisfies the whole of its part of the pattern, and then every definition is written. A node that nothing defines matches `()` but no label or property, and stays a bare reference in the output.

Diagnostics go to standard error.

### 2.6 Definitions the reader drops

For a second definition of an identifier (`duplicate-definition`), and for a relationship that names other end nodes (`endpoint-conflict`), `gram-frame` drops the element, and reports the span of its identifier. It also drops, with no diagnostic, every relationship written on a dropped element: in `(c)-[s:U]->(a:X)`, where `a` is already defined, `s` is gone. `match` therefore overwrites the reported identifier with blanks in a working copy of the file and reads the copy again, until neither diagnostic remains. Byte positions do not move. Each element whose identifier was blanked gets it back by its position, and is matched and written like any other definition. Comments are attached in the same reading. The problems reported are those of the file as written. An error that only the second reading shows, such as a bare word in a dropped definition, leaves the file unsearched (2.5).

Tests cover a dropped node, a dropped relationship, one with its end nodes defined inline, and a relationship on a dropped node, comparing labels, properties, positions, and leading and trailing comments. They also show that a file with a kind conflict is reported and not searched.

### 2.7 Exit status

The statuses are those of ADR-009, section 2.3, as amended: 0 success and yes, 1 the command ran and the answer is no, 2 it could not do what was asked. For `match`: 0 when something matched, 1 when nothing did, 2 for any reported input problem, a usage error or trouble reading or writing. Status 2 applies even when matches were written, and under `-q`.

## 3. Alternatives Considered

3.1. **Match in an in-memory Relate database.** Rejected: results would have to be mapped back to source positions, including anonymous elements, and input that does not load could not be searched.

3.2. **Copy matches from the source text.** Rejected: one path statement can hold several elements, so a match of one of them would have to cut the path apart or bring elements that did not match.

3.3. **Look up by a bare word, or by a pattern on ``@id``.** Rejected: a bare word reads like a file name, and ``@id`` is not written as a property in the files.

3.4. **A new exit status for "no match", leaving the other commands as they are.** Rejected: 1 would mean a bad file everywhere and something else to anyone who knows `grep`.

3.5. **Search only input that passes `check --join`.** Rejected: finding the two definitions of an element after a bad merge is a main use.

3.6. **Search whatever parses.** Rejected: with values skipped or misread, "no match" could not be trusted.

3.7. **Read `tree-sitter-gram` directly.** Rejected: it keeps every definition, but identifiers, values, tags and comments would be read a second way that could disagree with `check`, against ADR-016.

3.8. **Write the first definition only and report where the others are.** Rejected: the definitions could not be compared in the output.

3.9. **Read the reported span of a dropped element on its own.** Rejected: relationships written on a dropped element are lost without a diagnostic, so they have no span to read.

3.10. **Change `gram-frame` to keep every definition.** Rejected for now: `match` would wait on a release. It would replace the second reading of 2.6.

## 4. Consequences

- Matching is relate-gram's own code. It can drift from Cypher, and the comparison test of 2.3 is what holds it.
- The amended exit statuses (ADR-009) break scripts that test for 1 from six commands. That change can ship before `match`.
- Reading dropped definitions depends on the identifier span `gram-frame` reports. The pinned version and the tests of 2.6 guard it. A file with duplicates is read more than once.
- `match` on one file of a divided graph reports the references into other files and exits with 2. Searching the directory avoids this.
- Output taken from input with duplicates holds the duplicates, and with undefined references holds those, so it fails `check --join`.
- For identified elements, merging `--empty-ends` output back into the original does not overwrite the end nodes, and whole output can overwrite newer values with older ones. Anonymous elements cannot be merged back: a relationship with an identifier and an anonymous end fails with `id.endpoints-differ`, and an anonymous relationship is added a second time (ADR-024, section 2.3).
- Every run reads all inputs. There is no index.
- Left for later: pattern forms gram cannot spell, opt-in ranges and regular expressions, patterns in other commands (RFC-010, questions 7.9 to 7.11), and output that includes neighbours beyond a match's own ends (7.2).
- Demo 16 gains the `match` half with the implementation.

## 5. Related

- RFCs: [RFC-010](../rfc/RFC-010-match-elements.md)
- Uses: [ADR-009](ADR-009-command-line.md), section 2.3 (exit status)
- Builds on: [ADR-020](ADR-020-strict-check.md) (one identifier space), [ADR-021](ADR-021-canonical-form-for-stored-graphs.md) (written forms and comments), [ADR-016](ADR-016-gram-frame-as-the-semantic-layer.md) (`gram-frame`), [ADR-025](ADR-025-gram-profiles.md) (data rules)
- Problem demo: `demos/16-match-without-tools`

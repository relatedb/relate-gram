---
id: ADR-025
title: Gram Profiles
status: accepted
rfcs: [RFC-001, RFC-002, RFC-004, RFC-009, RFC-010]
created: 2026-12-31
---

# ADR-025: Gram Profiles

> Amended 2027-01-01 while implementing: section 2.7 asked for `\/` at the start of a string value, citing ADR-006. ADR-013 had already dropped that escape for values, and it stays dropped; names keep it.

> Amended 2027-01-01: `normalize` is a command of the Rust crate only. The Python and TypeScript packages do not have it, so where this record says the three implementations agree, that holds for reading, writing and `check`, and `fix` in Python, not for `normalize`.

## 1. Context

A tool that reads gram graph notation as property-graph data has to choose which gram it accepts and what the accepted text means. One choice does not fit every job. Loading a database needs text with exactly one reading. Converting someone's file should take as much gram as possible. Repairing a file assumes its author was aiming at something in particular. Searching with a pattern reads `(ada)` as a variable, where a data file reads it as the element named `ada`.

`relate-gram`, a command and library that loads gram into the embedded graph database Relate, checks it and rewrites it, has several such choices today without naming them as a set, and the data rules are loose in two places:

- One string has many spellings. `London`, `"London"`, `'London'` and `` `London` `` all load as the string `London`, and a fenced block loads as the same word followed by a newline. A bare `London` is also what Cypher reads as a variable, so text copied between the two changes meaning.
- A tag means nothing unless it is one of nine type names. ``md`# Title` `` loads as a plain string with a `value.tag-dropped` warning, and so does a misspelled ``Date`2024-01-15` ``, which its author meant to be a date.

The commands also disagree about tags: on one file, `normalize` writes `t: x` for ``t: md`x` ``, while `normalize --lines` writes ``t: md`x` ``. The first goes through a scratch database, which has no place to keep a tag.

The problem demo `demos/15-gram-profiles` shows these cases with plain shell tools: `grep` cannot find a value spelled in several ways, `sed` and `tr` cannot change the spellings without also changing booleans, names or text inside a string, and `check` reports a misspelled type name the way it reports `md`.

## 2. Decision

### 2.1 A profile is what is accepted and what it means

Four profiles are named. A format is a way of writing a graph, not a profile: the multiline form (one property per line), the stream (one element per line, written by `--lines`) and the layout directory (a graph divided into files). A header record is the `{...}` that may open a file and describe the graph as a whole.

| Profile | Used by | Accepts | Meaning |
|---|---|---|---|
| input | `normalize` | any gram the grammar parses | text to convert to the data profile |
| data | `check`, `load`, `sum`, `merge`, `part`; the output of every writer | the strict property-graph subset, with the string rules of 2.2 and the tags of 2.3 | a property graph |
| storage | `check --require-ids`, `check` of a layout directory, `identify` output | the data profile plus the identity rules of ADR-020 and ADR-023 | a graph kept in files |
| pattern | `match` and `--match` options (RFC-010, proposed) | element-sized patterns | a Cypher `MATCH` pattern |

`fix` has no profile of its own: it reads text that is meant to be in the data profile (2.5). `check --join` reads several inputs under the data profile and adds the rules for how they refer to each other; it does not require identifiers.

An extension widens the input and data profiles by the constructs it names. `annotations` (ADR-019) is the only one. Values inside an annotation follow 2.2 and 2.3.

### 2.2 Data strings are quoted or tagged

A string value in the data profile is written in one of two ways:

- double-quoted or single-quoted;
- a tagged string with a tag of 2.3, either inline (``date`2024-01-15` ``) or fenced (a fence of three backticks followed by the tag).

A bare symbol used as a value is the error `value.string-unquoted`. A backticked or fenced string without a tag is the error `value.string-backticked`. Both apply to a value alone, inside an array, and in the header record. `true` and `false` remain booleans.

The rule covers values. Identifiers, labels, relationship types and property keys keep the spellings they have today, including backticked names such as `` `Big Person` ``.

A writer that produces a literal anew (`export`, the multiline form, the stream, a `fix` correction or a `normalize` mapping) emits plain strings double-quoted, including strings that happen to be symbols, and tagged strings inline. The default form of `normalize` and `fix` leave a literal the data profile accepts as written, single quotes and fences included.

### 2.3 A tag must map to a known type

Tags are lower case and matched exactly. There are two groups.

**Value tags** name a Relate type. The content is validated, and a bad value is `value.tag-content`, as ADR-011 defines: `date`, `time`, `localtime`, `datetime`, `localdatetime`, `duration`, `point`, `uuid`, `embedding`.

**Text tags** name the language of a string. The type is string, the content is not validated, and `check` reports nothing:

| Tag | Content |
|---|---|
| `md` | Markdown |
| `html` | HTML |
| `css` | CSS |
| `svg` | SVG |
| `json` | JSON |
| `yaml` | YAML |
| `sql` | SQL |
| `cypher` | Cypher |
| `gram` | gram |

Any other tag is the error `value.tag-unknown`, naming the tag and listing the known ones. That includes `re`, `week`, `weekDate` and capitalized spellings. The `--tags warn|error` setting is removed, since no unknown tag is left to warn about.

Adding a tag is an amendment of this list. A text tag may not reuse a name that the pattern profile uses for a test (2.6).

`cypher` and `gram` name the language of a string here. The pattern-rs project uses the same words as tags for schema constraints, a use outside the data profile.

**Equality.** A text tag does not make a value different: ``md`x` `` equals `"x"`. When `merge` or the header record of `sum` combines equal values and one has a tag, the tag is kept. When the two have different text tags, the later one is kept. Value tags are part of the value.

**Text tags and the database.** A database stores the content as a string and has nowhere to keep the tag. `load` reports each text tag it cannot keep with the warning `value.tag-dropped`, and `export` writes a quoted string. Commands that work on text alone (`normalize`, `sum`, `merge`, `part`, `identify`, `fix`) keep the tag. In an array, text-tagged and plain strings are one kind and may be mixed; a value tag mixed with anything else stays `value.array-mixed`.

### 2.4 `normalize` accepts any valid gram

`normalize` reads the input profile and writes the data profile, under four rules:

1. Its output passes `check`.
2. Running it on its own output changes nothing.
3. A construct with no mapping is an error at its position, naming the construct. Nothing is dropped or approximated silently.
4. It works from the file's own parse, with no database.

**The default form** keeps the input's statements, their order, their layout and their comments, and rewrites only what the data profile does not accept. Identifiers stay as written, anonymous elements stay anonymous, paths stay paths, and annotations stay as written when the extension is on. Several files, or a directory, are written one after another in the byte order of their paths, under one header record; more than one header record stays `file.duplicate-record`. The root file of a layout directory contributes its own header keys, without the keys that describe the layout (`files`, `partition` and the `composite-property-graph` kind).

**The multiline form and the stream** (`--format multiline`, `--format lines`) rearrange the graph into the orders ADR-021 defines and write every plain string double-quoted. They do not cover annotations.

`--strip-comments` leaves every comment out, documentation comments included, in all three forms. A line that held only a comment is removed with it, as is the space before a trailing comment. It is off by default, the stream included. It serves line tools, which expect one element per line, comparing two graphs, and sharing a file without its notes. No other command takes the flag; their output can be piped through `normalize`.

The options `--identity`, `--node-id-property` and `--relationship-id-property` are removed from `normalize`. Naming elements is the work of `identify`.

The first mappings are those that keep the meaning:

| Input | Output |
|---|---|
| bare symbol value, `London` | `"London"` |
| untagged backticked or fenced string | double-quoted string |

An unknown tag, a range, a measurement, a nested map, an undirected or double-headed arrow, a missing relationship type, a repeated definition and pattern notation are refused until a mapping is defined for each. A mapping added later turns an error into a result. A mapping that loses information or has to choose (an arrow's direction, for one) is applied only when the caller asks for it by name.

### 2.5 `fix` repairs mistakes

`fix` reads a file that is meant to be in the data profile and is not. It applies a correction when the file's meaning is plain, or when the author supplies the missing choice on the command line. It changes only the text it corrects, so comments and layout stay. It does not convert constructs from the wider grammar. Where the author supplies a choice, the correction may remove an arrowhead.

| Correction | Outcome |
|---|---|
| `value.string-unquoted`, `value.string-backticked`: quote the string | new |
| `construct.double-colon`, `rel.arrow-family`, `value.array-mixed` (integers among decimals) | kept |
| `rel.no-type` (`--rel-type`), `rel.undirected` and `rel.bidirectional` (`--direction`), `value.octal` (`--octal`) | kept: the author makes the choice |
| `--format NAME` (`format.drift`): rewrite the whole file | removed: rewriting a whole file corrects no mistake; `normalize --format` writes that text |
| `value.tag`: delete the tag under `--tags error` | removed, with `--tags` |

`value.tag-unknown` has no fix. The author may have meant a known tag, a plain string, or a type that is not supported. Errors without a fix are listed and annotated as ADR-010 defines.

### 2.6 The pattern profile

RFC-010 holds what a pattern matches. Two rules tie the pattern profile to the data profile:

1. **Every element written on its own, as the stream writes it, is a valid pattern, and matches itself.** Annotations are outside this rule, and so is a path the stream keeps whole because it passes through an unnamed node (ADR-021, section 2.2): it holds more than one relationship, and is not a pattern. A tagged value matches by its content and type; a text tag does not have to be present in what is searched, since a database does not keep it.
2. **Strings are spelled as in data.** A pattern writes `city: "London"`. A bare word as a value is an error that suggests the quoted form.

The names of test tags, such as `re`, are outside the data tags, so a line copied from a data file cannot become a test.

### 2.7 One escape rule in all three languages

The Rust crate (parser and writers) and the Python and TypeScript packages apply identical escaping and unescaping to double-quoted, single-quoted and backticked literals. Backticked literals still arise, as tagged values in data and as any string in the input profile.

| Literal | Read | Written |
|---|---|---|
| double-quoted, single-quoted, backticked | a backslash before `b`, `f`, `n`, `r`, `t`, `/`, a backslash or the literal's own quote character is an escape; any other backslash sequence, and a raw newline, is `parse.error` | double-quoted for plain strings, backticked for tagged ones; the backslash, the literal's quote character, newline, carriage return, tab, backspace and form feed are escaped |
| fenced | no escapes; the content is taken as written | never produced anew; kept as written by the default `normalize` and by `fix` |

A value that begins with `/` is written as it is (ADR-013; ADR-006 gives the `\/` escape for names). Text is unescaped once, by the reader. Conformance cases hold the three implementations to the same result: each escape in each literal style, the quote characters of the other styles, a backslash before an ordinary letter, and tagged strings holding backticks, backslashes and newlines. A value read from any accepted spelling, written and read again, equals the first reading.

### 2.8 Comments are preserved

A command that reads gram text and writes gram text keeps its comments, unless the caller asks `normalize --strip-comments` to drop them. A writer that edits in place leaves them where they are; one that lays the text out anew places them as section 2.7 of ADR-021 says. Loading ignores comments, and `export` writes none.

## 3. Alternatives Considered

3.1. **Keep bare words and backticked strings as string spellings.** Rejected: one string keeps five spellings, and a bare word keeps reading differently in gram and in Cypher.

3.2. **Keep dropping unknown tags with a warning.** Rejected: a misspelled type name loads as a string, and the warning is the only sign.

3.3. **Accept any tag as a text tag.** Rejected for the same reason: `Date` or `datetme` would be accepted as a language name.

3.4. **Remove backticks entirely, with a quoted tag form such as `date'2024-01-15'`.** Rejected: the grammar writes a tagged string only with backticks or a fence, so this needs a change in tree-sitter-gram and then in gram-frame.

3.5. **Keep a text tag in the database, in a companion property or a metadata node.** Deferred to ontology support: either adds data that Cypher queries see, and an ontology is the place to record what a property holds.

3.6. **Let `fix` convert any gram.** Rejected: a command that repairs by guessing at unfamiliar constructs changes what a file says. Conversion belongs to `normalize`.

3.7. **Warn about bare and backticked strings for one release before refusing them.** Not adopted: the three implementations would carry two rule sets, and `normalize` or `fix` converts an existing file in one step.

3.8. **Let `normalize` keep loading into a scratch database and carry tags and comments through.** Rejected: the database reorders elements and generates identifiers, so neither has a reliable place to return to.
3.9. **Strip comments from the stream by default, or offer the flag on every writing command.** Rejected: the stream is also used to exchange graphs and write them in bulk, where comments would be lost on the way back, and a pipe through `normalize` serves the other commands.

## 4. Consequences

- **Breaking.** Existing files with bare or backticked strings, and files with other tags, fail `check` and `load`. `normalize` converts the strings, and `fix` quotes them in place keeping comments. An unknown tag needs a person. A script that passes `--tags` must drop the option: `--tags warn` has nothing left to select, and `--tags error` is now the behaviour for unknown tags. The release notes and `docs/supported-gram.md` give these steps.
- Canonical output (the multiline form, the stream and `export`) changes wherever a string is a symbol, including `kind: "property-graph"` and the root file of a layout directory. Conformance expectations, demo fixtures and `expected.txt` files change with it, and files kept in git show a one-time diff.
- The default form of `normalize` changes: it no longer reorders elements, generates identifiers or drops the header record. Anyone relying on it for a sorted form uses `--format lines`.
- `check --format` still reports `format.drift`, and its message points to `normalize`.
- `sum`, `merge`, `part`, `identify`, the multiline form and the stream already keep comments (ADR-021, section 2.7). The default form of `normalize` still drops them until it is rebuilt as 2.4 describes.
- A graph with text tags does not round-trip through a database: the tags are gone on export. This is an accepted limitation until ontology support can record them.
- The Rust crate and the Python and TypeScript packages change together, held to the same conformance cases. New codes: `value.string-unquoted`, `value.string-backticked`, `value.tag-unknown`.
- `docs/supported-gram.md` gets the profile table, the string rules and the tag list.
- This settles RFC-002 question 7.6: an unknown tag is an error. RFC-002 goal 3.4, a fact such as "this string is markdown" surviving a round trip through a database, stays open until ontology support.
- Once accepted, this amends ADR-006 (string spellings, unknown tags, the `tags` setting), ADR-013 (strings that are symbols are written quoted), ADR-017 and ADR-018 (the packages' `normalize`), ADR-020 (`--tags`), ADR-009 (`normalize`, `--tags`), ADR-010 (the correction table), ADR-011 and ADR-012 (tags outside the nine value tags; text tags are not among the tags of the shared value model, gram-value), ADR-021 (spelling of strings, `format.drift` has no fix), ADR-022 (strings in the root file) and ADR-024 (equality of tagged strings).
- Testable: every element in the conformance cases that the rule of 2.6 covers, run as a pattern, matches itself; every `normalize` output passes `check` and is a fixed point.

## 5. Related

- RFCs: RFC-001, RFC-002, RFC-004, RFC-009, RFC-010
- ADRs: ADR-006, ADR-007, ADR-009, ADR-010, ADR-011, ADR-012, ADR-013, ADR-017, ADR-018, ADR-019, ADR-020, ADR-021, ADR-022, ADR-023, ADR-024

# What is supported, and why

`relate-gram` loads a strict subset of [gram](https://github.com/gram-data/tree-sitter-gram): the part that
maps directly to Cypher's property graph model. A file that uses anything else is rejected with an
error that names the construct, shows where it is, and says what to write instead. Nothing is
approximated or dropped silently. `load` reports the two things a database has no place for, a text tag
and the top-level record's properties, as warnings.

Run `relate-gram check FILE` to find every problem in a file at once.

## Which commands take what

| Profile | Commands | Accepts |
|---|---|---|
| data | `check`, `load`, `sum`, `merge`, `part`, and the output of every writer | the strict subset this page describes |
| input | `normalize` | the same, and also strings written bare, backticked or fenced, which it rewrites |
| storage | `check --require-ids`, `check DIR`, the output of `identify` | the data profile, with the identity rules for graphs kept in files |

`fix` reads a file that is meant to be data and is not, and corrects mistakes in it (below). The
patterns of [`match`](#finding-elements-match) are gram under a third profile (ADR-026). The profiles are
ADR-025.

## Strings

A string value is written in double or single quotes, or as a tagged string with a known tag:

```gram
{city: "London", nick: 'Ada', born: date`1815-12-10`, bio: md`# Ada`}
```

- A bare word as a value (`city: London`) is `value.string-unquoted`. `true` and `false` are booleans.
- A backticked or fenced string without a tag (``city: `London` ``) is `value.string-backticked`.
- The rule is about values. Identifiers, labels, relationship types and keys are written as before,
  backticked where they need it (`` `Big Person` ``).
- In a quoted or inline tagged string a backslash before `b`, `f`, `n`, `r`, `t`, `/`, a backslash or
  the string's own quote character is an escape; any other backslash sequence, and a raw line break, is a
  syntax error. A fenced string has no escapes and keeps its line breaks.
- Every writer (`export`, the multiline form, the stream, a correction) writes plain strings in double
  quotes and tagged strings inline.

## Tags

Tags are lower case and matched exactly. There are two groups.

- **Value tags** give a typed value: `date`, `time`, `localtime`, `datetime`, `localdatetime`,
  `duration`, `point`, `uuid`, `embedding` (see [Typed values](#typed-values)).
- **Text tags** name the language of a string: `md`, `html`, `css`, `svg`, `json`, `yaml`, `sql`,
  `cypher`, `gram`. The value is a string and its content is not checked. A text tag does not make a
  value different (``md`x` `` equals `"x"`). The commands that work on text keep it; a database has
  no place for it, so `load` warns `value.tag-dropped` and `export` writes a quoted string.

Any other tag is the error `value.tag-unknown`, which lists the known ones.

## Supported

- **Nodes** `(a:Person:Admin {name: "Ada"})`: any number of labels and properties.
- **Relationships** `(a)-[k:KNOWS {since: 1840}]->(b)` and `(a)<-[:KNOWS]-(b)`: exactly one type, and a
  direction.
- **Paths** `(a)-[:R]->(b)-[:S]->(c)`: shorthand for the nodes and relationships they spell out.
- **Identifiers** `a`, `42`, `` `my id` ``: name an element so other parts of the file can refer to it.
  Each is stored as the property `@id`, and a later load matches by it.
- **Property values**: [strings](#strings), integers (decimal or `0x` hexadecimal, 64 bits), decimals
  (stored as 64-bit floats; a literal with more digits than a float holds loads as the nearest float and
  gets a `value.decimal-precision` warning), `true` and `false`, and arrays of one kind (`[1, 2, 3]`).
  A tag touches its string (``md`x` ``, or ```` ```md ```` for a fence), and nothing but blanks may follow a
  fence on its opening line.
- **Typed values**: a tagged string whose tag is one of nine names becomes a value of that Relate type
  (see the table below), and an array of strings with one such tag becomes a list of that type.
- **The top-level record** `{kind: "property-graph", name: "roster"}`: checked, and its properties are
  reported as not stored.
- **Comments**, `//` and `/** ... */`: ignored when loading. The commands that write gram text from gram text
  keep them; see [Comments](#comments).

### Typed values

| Tag | Relate type | Write | Example |
|---|---|---|---|
| `date` | DATE | `YYYY-MM-DD` (a year of four or more digits, optionally negative) | ``date`2024-01-15` `` |
| `time` | ZONED TIME | `hh:mm`, then optionally `:ss` and a fraction of 1 to 9 digits, then `Z` or `+hh:mm` (an offset is required) | ``time`10:30:00+01:00` `` |
| `localtime` | LOCAL TIME | `hh:mm` with optional `:ss` and fraction, no offset | ``localtime`10:30:00` `` |
| `datetime` | ZONED DATETIME | a date, `T`, a time with its offset, and optionally a zone name in square brackets | ``datetime`2024-01-15T10:30:00+01:00[Europe/Paris]` `` |
| `localdatetime` | LOCAL DATETIME | a date, `T`, a local time | ``localdatetime`2024-01-15T10:30:00` `` |
| `duration` | DURATION | an ISO 8601 duration with an upper-case `P`; a number may have a leading `-`; only seconds may have a fraction | ``duration`P1Y2M3DT4H5M6.789S` `` |
| `point` | POINT | `SRID=n;x y` for 4326 or 7203, `SRID=n;x y z` for 4979 or 9157; geographic points are longitude then latitude, with latitude between -90 and 90; the SRID is required | ``point`SRID=4326;-74 40.7` `` |
| `uuid` | UUID | 32 hexadecimal digits in 8-4-4-4-12 groups | ``uuid`123e4567-e89b-12d3-a456-426614174000` `` |
| `embedding` | VECTOR | Base64 of a SafeTensors buffer holding one vector of `F32`, `F64` (and `F16`, `BF16`, see below) with 1 to 4096 finite elements | ``embedding`QAAAAAAAAAB7ImVtYmVkZGluZyI6eyJkdHlwZSI6IkYzMiIsInNoYXBlIjpbMl0sImRhdGFfb2Zmc2V0cyI6WzAsOF19fSAgAACAPwAAAMA=` `` |

A recognized tag with content that does not follow its form is an error, never a plain string.
A tagged string whose tag the reader cannot lower at all (a tag spelled `true`, for example) is a
`construct.unsupported` error at the value, where it was a dropped tag before the reader changed (ADR-016).

The forms are the known tags of [gram-value](https://github.com/gram-data/gram-value) (ADR-012), narrowed for Relate:
a time or datetime needs an offset (Relate would otherwise assume UTC without saying so), and a point needs one of
the four SRIDs with the matching number of coordinates. Seconds are optional (`10:30` is `10:30:00`); second 60
and `24:00:00` are not accepted. The tags `week` and `weekDate`, which gram-value knows, are not recognized here: they
are `value.tag-unknown` like any other unknown tag. The forms are ISO 8601 extended format, with three extensions that Relate itself reads and prints: a negative year, a zone name in
brackets after a datetime's offset (RFC 9557 notation), and a sign on each number of a duration, because a
duration keeps months, days and nanoseconds apart and their signs can differ. A leading `-` before the `P` of
a duration, weeks, and a fraction on anything but seconds are not accepted. `check` verifies the form
and the ranges of every typed value without a database; whether a zone name exists, and whether the offset
is that zone's, is only known when the file is loaded.

### Vectors

The `embedding` tag carries a Relate vector of floats: `F32` is `FLOAT32` and `F64` is `FLOAT64`, and the
content is the format of [gram-value](https://github.com/gram-data/gram-value)'s `embedding` tag, which is
machine output (nothing here asks you to write one by hand). Export writes every float vector this way, and
the text loads back to the same vector. Three limits are Relate's, not the tag's, and `check` finds them without
a database: a vector has at most 4096 elements, no element may be NaN or an infinity, and a property holds one
vector, not a list of them.

`F16` and `BF16` (`FLOAT16` and `BFLOAT16`) do not load: Relate 1.7 no longer supports those two vector
kinds (before 1.7 they needed `RELATE_PREVIEW=float16-coordinate-types`). A load that holds such an embedding
stops before writing anything and reports every one of them; `check` cannot ask the database and passes the file.
`F32` and `F64` are unaffected.

A vector of an integer kind (`INTEGER8` to `INTEGER64`) cannot be written in gram: exporting a database that
holds one fails and names it, and says that `embedding` carries float vectors only.

## Extensions

An extension accepts a construct that the strict subset rejects, by a documented mapping to the property graph. Extensions are off unless you name them (`--extension NAME`, repeatable, on `check`, `load`, `export` and `normalize`; `fix` takes none), and with none named nothing above changes. The library takes the same names in `LoadSettings::extensions` and `ExportSettings::extensions`. An unknown name is `extension.unknown` and lists the known ones. The decision is ADR-019.

### `annotations`

> Experimental: the mapping may change after feedback on the first release.

An annotation (`@k(42) (n)`, `@@id:Label @k(42) (n)`, or the bracket spelling `[id:Label {k: 42} | (n)]`) decorates one node or one relationship. Several `@` annotations in a row merge into one. With the extension on, each loads as one relationship:

| Annotation of | Stored as |
|---|---|
| a node | a self-loop on the node, typed `@` followed by its label (`@Doc`), or `@` when it has none; its record is the relationship's properties and its identifier is its `@id` |
| a relationship | a relationship between the same two nodes, typed the same way, that also carries `@of`, the identity of the annotated relationship (its `@id`, or the value of the relationship identity property); the annotated relationship needs an identifier |

An annotation with no identifier is matched on reload by its target and type, so loading the file again updates it. Two such annotations of one type on one target are the error `annotation.duplicate`. An annotation has at most one label. The target may be defined later in the file, and may be a relationship that the database already holds if the file restates it. `export` writes annotations last, in the bracket spelling (`[id:Label {k: v} | target]`), and checks every `@of` link: a link that names no relationship, or one that joins other nodes, fails the export and lists the offenders. A self-loop of an `@` type that you made in Cypher exports as an annotation too. With the extension off, such a self-loop exports as an ordinary relationship whose type is quoted, and an export that holds a relationship annotation fails and names the extension.

In Cypher an annotation type needs backticks (``MATCH (n)-[r:`@Doc`]->(n)``). Untyped patterns see annotations as relationships; exclude them with `WHERE NOT type(r) STARTS WITH '@'`.

| You wrote | Error code | Write instead |
|---|---|---|
| `[x:A:B \| (n)]` | `annotation.labels` | Keep one label |
| two annotations of one type on one target, neither with an identifier | `annotation.duplicate` | Give each an identifier, or merge them |
| `[x \| [y \| (n)]]` | `annotation.nested` | Annotate a node or a relationship; nesting is not supported |
| `@k(1) (a)-[:R]->(b)-[:S]->(c)` | `annotation.target` | Annotate one node or one relationship |
| `@k(1) (a)-[:R]->(b)` | `annotation.anonymous-target` | Give the relationship an identifier: `(a)-[r:R]->(b)` |
| a relationship annotation whose target is in neither the file nor the database, or an export whose `@of` names no relationship | `annotation.missing-target` | Restate the relationship; on export, set `relationship_id_property` if the load used one |
| `@of` on a relationship that is not an `@` type, or that joins other nodes than its target | `annotation.invalid` | Repair the data in Cypher |
| `--extension gramdoc` | `extension.unknown` | Use a known extension name |

## Rejected, and what to write instead

| You wrote | Error code | Write instead |
|---|---|---|
| `(a)-->(b)`, `(a)-[{since: 1}]->(b)` | `rel.no-type` | Give the relationship a type: `(a)-[:KNOWS]->(b)` |
| `(a)-[:A:B]->(b)` | `rel.many-labels` | A relationship has exactly one type; keep one and move the other to a property |
| `(a)--(b)`, `(a)-[:T]-(b)` | `rel.undirected` | Pick a direction: `(a)-[:T]->(b)` |
| `(a)<-->(b)`, `(a)<-[:T]->(b)` | `rel.bidirectional` | Pick a direction, or write two relationships |
| `(a)==>(b)`, `(a)~~>(b)` | `rel.arrow-family` | Use a thin arrow: `(a)-[:T]->(b)` |
| `[x \| (a), (b)]` | `construct.subject-pattern` | Write the nodes and relationships separately |
| A `match` pattern that is not one node or one relationship with its two ends, or more than 1,000 patterns or 64 KiB of pattern text in one run | `match.pattern` | Give each node or relationship as its own pattern, with `-e` or `-f` |
| A pattern nested more than 256 levels deep | `construct.unsupported` | Flatten the document; nesting is pattern notation, which is not loaded anyway |
| `@desc("x") (a)` | `construct.annotation` | Remove the annotation and put the information in a property, or name the `annotations` extension (see Extensions below) |
| `(a::Label)`, `{k:: 1}` | `construct.double-colon` | Use a single colon |
| `{city: London}` | `value.string-unquoted` | Quote it: `{city: "London"}` |
| ``{city: `London`}``, or a fence with no tag | `value.string-backticked` | Write it in double or single quotes |
| ``{d: Date`2024-01-15`}``, ``{d: week`2024-W01`}`` | `value.tag-unknown` | Use a known tag (see [Tags](#tags)), or a quoted string |
| `{r: 1..5}` | `value.range` | Store the bounds as two properties (`low: 1, high: 5`) |
| `{h: 168cm}`, `{w: 3.5kg}` | `value.measurement` | Store a number and a unit (`height: 168, unit: "cm"`) |
| `{m: {k: 1}}` | `value.map` | Flatten the entries into separate properties |
| `{o: 010}` | `value.octal` | Write the value in decimal (`8`) or hexadecimal (`0x8`) |
| `{n: 9223372036854775808}` | `value.integer-range` | Integers must fit in 64 bits; use a string for larger numbers |
| `{xs: [1, "a"]}`, `{xs: [1, 2.5]}` | `value.array-mixed` | An array holds one kind of value; write every element as that kind (`[1.0, 2.5]`) |
| ``{xs: [date`2024-01-01`, "x"]}`` | `value.array-mixed` | An array of typed values uses one tag throughout |
| ``{when: date`2024-13-45`}``, ``{t: time`10:30`}`` (no offset), ``{g: point`SRID=4326;POINT(1 2)`}`` | `value.tag-content` | Write the content in the form the tag takes (see Typed values above); the message says what is wrong |
| ``{e: embedding`...`}`` with 4097 elements, or an element that is NaN or infinite | `value.tag-content` | Relate stores at most 4096 finite elements; the message names the dimension or the index |
| ``{es: [embedding`...`, embedding`...`]}`` | `value.tag-content` | Write one property per vector; a list of vectors has no Relate type |
| ``{e: embedding`...`}`` of dtype `F16` or `BF16`, | `value.tag-content` | Use `F32` or `F64`; Relate 1.7 does not support 16-bit vectors (found at load time, not by `check`) |
| `{k: 1, k: 2}` | `key.duplicate` | Write the key once |
| `{"": 1}` | `key.empty` | Give the property a name |
| `{"@k": 1}` | `key.reserved` | Keys that start with `@` are written by the loader; rename it |
| `(a:L)` then `(a:M)` | `id.duplicate-definition` | Define an element once, then refer to it by its identifier: `(a)` |
| `(a)-[a:R]->(b)` | `id.kind-conflict` | An identifier names a node or a relationship, not both |
| `(a)-[r:R]->(b)` then `(a)-[r]->(c)` | `id.endpoints-differ` | A repeated relationship identifier must connect the same two nodes |
| `(a)-[r]->(b)` and `r` is never defined | `id.rel-never-defined` | Define it once with a type: `-[r:R]->` |
| `{kind: "schema"}` | `file.kind` | Only `property-graph` files are loaded |
| `(a)-[:R]->(b)` and `b` is defined in no input (`check --join`) | `id.undefined-reference` | Define the node, or remove the reference; `(b {})` defines a node with no content |
| An element with no identifier (`check --require-ids`) | `id.missing` | Give every element an identifier |
| A file that is not written in the multiline format (`check --format multiline`), such as `(a {x: 1})` on one line | `format.drift` | `relate-gram normalize --format multiline` writes the multiline text, with its comments |
| A `root.gram` of a layout directory with an element, a `kind` other than `composite-property-graph`, no `files` or a `files` that is not a power of two from 1 to 65536, or a `partition` other than `sha256` (`check DIR`) | `layout.root` | Write the root file as `relate-gram export --dir` does |
| In a layout directory, a `*.gram` file that is not `root.gram` or a partition file named for this `files` (`p00.gram` to `pff.gram` for 256), at any depth | `layout.file-name` | Move or rename the file; partition files are written only by `export --dir` |
| In a layout directory, an element in a file other than the one its partition key selects, such as after a merge across a change of `files` | `layout.misplaced` | The message names both files; write the layout again with `export --dir` from a database loaded from the merged directory |
| In a layout directory, a node identifier that contains `~` | `id.tilde-in-node` | `~` is reserved for relationship identifiers |
| In a layout directory, a relationship identifier that is not `start~suffix` | `id.relationship-shape` | Name it after its start node: `` `ada~k1` `` |
| In a layout directory, a relationship identifier whose text before `~` is not its start node | `id.source-mismatch` | Write the relationship from the node it starts at, or rename it |
| In a layout directory, an identifier in the minted form (`w..._n.17`) whose root prefix is not `w` and 8 to 10 characters of `a-z2-7` | `id.prefix-shape` | That form is reserved for identifiers a tool mints |
| `identify --generate property:NAME` on a node that lacks the property | `identify.property-missing` | Give the node the property, or name the node with an identifier of its own |
| `identify --generate property:NAME` on a value that is not a string or an integer, is empty, contains `~`, or has the minted form | `identify.property-unusable` | Use a different property, or change the value |
| `identify --generate property:NAME` with two nodes holding one value, or a value equal to another node's identifier | `identify.property-duplicate` | The message lists the nodes by position; the value must be unique |
| `identify` with a prefix and counter that would issue an identifier the input already holds | `identify.reissue` | Take a later `--start`, or let the writer's own counter continue |
| `identify` of input it cannot take (not one file or one layout directory, no writer prefix) | `identify.input` | Pass one file or one layout directory |
| Two files of a directory, or of the inputs of `check --join`, that open with a header record, identical ones included | `file.duplicate-record` | Keep one. The message prints the commands, such as `relate-gram merge a.gram b.gram -o graph.gram` |
| `sum` of header records whose values for a key have different types, or differing `embedding` values | `header.type-conflict` | Give the key one type in every input |
| `part` of a graph whose header record has a `files` or `partition` key | `header.reserved-key` | Rename the key; the root file of a layout uses it |
| `sum` renames an identifier such as `issue#42` to `issue#43` and no input has `issue` (a warning) | `id.counter-without-base` | Nothing to do, unless the number belongs to the name |

These are the codes `check`, `load`, `normalize`, `sum`, `merge` and `part` report, and `identify` for the `identify.*` rows (none of them has a fix: naming an element is a choice of the writer, ADR-010 section 4). The rows marked `check --join`, `check --require-ids` and `check --format multiline` are reported only with that option, and the `layout.*` and the identifier-shape rows only by `check` on a layout directory (below).

`--format multiline` and `--format lines` (or `--lines`) on `export` and `normalize` write one property or one element per line (ADR-021); they do not cover the `annotations` extension, and combining them is a usage error.

### Layout directories

A `root.gram` may hold more keys than the three that describe the layout: they are the header record of the graph,
and their values follow the same rules as any record, so `v: {k: 1}` is `value.map` in every command that reads the
directory.

`relate-gram export --db PATH --dir DIR [--files N]` writes a graph as a directory (ADR-022): `root.gram` (the
record `kind: "composite-property-graph"`, `files`, `partition: "sha256"`), one multiline partition file for each
partition that has elements (`p000.gram` to `pfff.gram` for the default 4,096), and a `.gitignore` for the files
Relate keeps beside a graph. An element is in the file that a hash of its identifier selects, and a relationship is
in the file of its start node, so two people who change different elements rarely touch the same file. Every
element needs an identifier, and a relationship's is its start node's identifier, a `~` and a suffix
(`` `ada~k1` ``); export lists the elements that do not qualify. `check`, `load` and `normalize` take the
directory and read it as one graph; `check DIR` adds the layout and identifier-shape rows above and implies
`--require-ids`. The number of files changes only by `export --dir DIR --files N`, which rewrites the whole graph.

### Naming elements: `identify`

`relate-gram identify INPUT` gives an identifier to every element that has none, and writes the file in the
multiline form (ADR-023 section 2.9). An identifier that is already there is kept, whatever its
shape (the multiline writer drops backticks an identifier does not need), and a graph in which every element has one is only normalized. INPUT is a file, `-` or a layout directory;
a directory is read as one graph and every changed element is written to the partition file its identifier selects.

```bash
relate-gram identify graph.gram                      # name what has no identifier; the file is rewritten
relate-gram identify graph.gram -o named.gram        # to another file, or `-o -` to standard output
relate-gram identify graph --all --mapping old.tsv   # rename everything; record `old<TAB>new`
relate-gram identify graph.gram --generate property:uuid   # nodes take the value of their `uuid` property
```

- **Identifiers.** The default generator, `prefix-counter`, writes `<prefix>.<counter>` for a node and `source~<prefix>.<counter>`
  for a relationship, where `source` is the final identifier of its start node in the stored direction.
  `property:NAME` takes a node's identifier from its string or integer property `NAME` (the property stays in the
  record), and mints only the suffix of relationships. Use a natural key when the graph already has one that is
  unique and does not change; use the default for everything else.
- **Writer.** The prefix is `w` and ten characters of `a-z2-7`, drawn on the first run that needs one and recorded
  with the next counter in the writer's own state file (`relate-gram/writer` under `$XDG_CONFIG_HOME`, else
  `~/.config`, else `%APPDATA%`); no gram file holds it. `--prefix P [--start N]` or `RELATE_GRAM_WRITER` and
  `RELATE_GRAM_COUNTER` take it from the caller instead and leave the state file alone. A copy of the state file
  (a cloned machine, a restored backup) would reissue identifiers, so a copy must take a new prefix: delete the
  file. `identify --delegate` prints the next sub-prefix (`P_1`, `P_2`, ...) and records it, for a helper that
  writes on this writer's behalf. A run that names nothing draws nothing and writes no state.
- **Report.** On standard error: elements read, kept and named; the generator, prefix and counter range; the files
  changed. `--json` prints the same as one object on standard output instead. `--all` says on standard error that the old identifiers are not
  recorded unless `--mapping FILE` (`-` for standard output, when the graph goes elsewhere and `--json` is not given) is
  given. `--mapping` needs `--all`, writes `old<TAB>new` with backslash, tab, newline and carriage return escaped as `\\`,
  `\t`, `\n` and `\r`, and is refused when the file is the input, the graph output, a file of the layout or the writer's state.
- **Exit status.** 0 for success, including nothing to name; 2 for a refusal or a usage error, and then no file has
  changed. The input must pass the join rules of `check --join` (without `--require-ids`) first.
- **Limits.** A relationship from a shared node (a hub) is written beside the hub, so writers adding relationships
  to one hub conflict in git; start relationships at the element being created. The same relationship typed twice
  without an identifier is two relationships. `--all` on a graph other people hold renames what they refer to.
  `identify` writes the multiline form, so a path through an unnamed node is split into single relationships.

### Comments

A comment, `//` or `/** ... */`, belongs to the text next to it and moves with it when the multiline form, the
stream (`--lines`), `sum`, `merge`, `part` or `identify` write a file anew (ADR-021 section 2.7):

| Where the comment is | Belongs to | Written |
|---|---|---|
| on lines of its own before an element or a path | that element, or the first of the path | directly above it |
| at the end of the line that opens or closes an element, or after the last property | that element | directly above it |
| before a property, or at the end of its line | that property | above the property; above the element where the element is on one line |
| before or inside the header record | the header record or its key | with it; in `root.gram` when a graph is divided |
| after the last element | the file | at the end; in `root.gram` when a graph is divided |

When `merge` or `sum` combine things, their comments are all kept, in the order of the inputs, and an identical
comment once. Comments play no part in whether two graphs are equal. The default form of `normalize` and `fix`
leave comments where they are. `export` has none to write, since a database has nowhere to keep a comment.
`normalize --strip-comments` leaves every comment out, in all its forms.

### Rewriting a file: `normalize`

`relate-gram normalize INPUT...` writes a file that passes `check`, with no database.

```bash
relate-gram normalize loose.gram -o data.gram        # quote the strings; leave everything else as written
relate-gram normalize a.gram b.gram -o one.gram      # several files, or a directory, under one header record
relate-gram normalize --format multiline data.gram   # one property per line, in a fixed order
relate-gram normalize --lines data.gram              # one element per line, for line tools
relate-gram normalize --strip-comments data.gram     # without the comments
```

By default it keeps the statements, their order, the layout, the comments and the identifiers, and rewrites
only the strings the data profile does not accept: a bare word, and a backticked or fenced string without a
tag, become double-quoted strings. Anything else `check` refuses, `normalize` refuses too, with the same
error. Running it twice changes nothing more. Several files are written one after another in the byte order
of their paths. `--format multiline` and `--format lines` rearrange the graph into a fixed order; they do not
cover annotations. To give elements identifiers use [`identify`](#naming-elements-identify); to get the
text a database would export, use `load` and `export`.

### Combining and dividing graphs: `sum`, `merge`, `part`

These commands work on the text of gram files, with no database (ADR-024). Each INPUT is a file, `-` or a
directory, and a directory is one input. The result is written in the multiline form, and only when there are no
errors.

```bash
relate-gram sum a.gram b.gram -o both.gram     # every element of both; a later `ada` becomes `ada#2`
relate-gram merge a.gram b.gram -o one.gram    # one `ada`: labels and properties united, the later value wins
relate-gram part graph.gram -o graph-dir       # a layout directory, without a database
```

- **`sum`** keeps every element. An identifier that an earlier input uses is renamed with a counter (`ada#2`), and
  the references of its input follow; a relationship named `ada~k1` follows its start node (`ada#2~k1`). Property
  values are never rewritten. Each input must define what it references. Differing header values accumulate into a
  list.
- **`merge`** takes elements with one identifier as one. Labels are united, a later property value or relationship
  type replaces an earlier one (the summary counts them), and later header values win. Anonymous elements are never
  combined. A node and a relationship cannot share an identifier (`id.kind-conflict`), and a relationship keeps its
  end nodes (`id.endpoints-differ`), so one with an anonymous end cannot be given in two inputs. Inputs may refer
  to elements that none of them defines; those are warnings.
- **`part`** writes one graph, which must pass `check --join`, as a layout directory. A node is in the file its
  identifier selects, a relationship in the file of its start node, and anonymous nodes (with the relationships
  that touch them) in the first file. Header keys go to `root.gram`.

A directory that `part` writes from a graph with anonymous elements, or with relationship identifiers that are not
`start~suffix`, can be read by `sum`, `merge` and `part` but does not pass `check`, `load` or `normalize` as a
layout directory, which apply the rules of the section above. Run `identify` before `part` to name anonymous
elements. `identify` keeps identifiers that are already there.

### Checking files as one graph

`relate-gram check --join INPUT...` reads every input (a file, `-`, or a directory with its `*.gram` files below
it, in the byte order of their paths) as one graph in one identifier space, and reports what no single file shows:
a node that no input defines (an error here; `check` of one file alone does not report it, and a load warns and creates an empty
node), an identifier defined in two inputs, an identifier used as both a node and a relationship, and a relationship
whose appearances in different inputs disagree. It is for graphs kept as many files, and for the result of a git
merge, which can be wrong without a conflict. `--require-ids` also reports every element with no identifier; it works without `--join` too, one file at a time. `--join` does
not take `--node-id-property` or `--relationship-id-property`. Neither new code has a mechanical fix: the repair is
a decision about which node was meant. The rules are in ADR-020; `demos/08-merge-check` shows it on a merge. A code never changes meaning; the full list,
with the warnings, is in
[`specs/001-phase1-load-export/contracts/diagnostics.md`](../specs/001-phase1-load-export/contracts/diagnostics.md).

## Fixing a file automatically

`relate-gram fix` applies the corrections above to the file's text, so you do not have to edit hundreds
of lines by hand. It never changes your file: by default it writes `people.fixed.gram` next to it, and it
will not replace an existing file of that name. Everything outside the corrected text, including
comments and line endings, stays exactly as it was.

```bash
relate-gram fix people.gram --rel-type KNOWS --direction right
# people.gram: applied 5 fix(es) in 2 round(s):
#   2 x rel.no-type: insert the relationship type KNOWS
#   ...
# wrote people.fixed.gram
relate-gram check people.fixed.gram        # compare the two files in your editor or with diff
```

| Error | What `fix` does | Needs |
|---|---|---|
| `rel.no-type` | Inserts the type: `-->` becomes `-[:KNOWS]->` | `--rel-type NAME` |
| `rel.undirected` | Adds an arrowhead: `--` becomes `-->` (right) or `<--` (left) | `--direction right\|left` |
| `rel.bidirectional` | Removes one head: `<-->` becomes `-->` or `<--` | `--direction right\|left` |
| `rel.arrow-family` | Writes a thin arrow: `==>` becomes `-->` | nothing |
| `construct.double-colon` | Writes `:` for `::` | nothing |
| `value.octal` | Writes the value in decimal: `010` becomes `10` or `8` | `--octal decimal\|octal` |
| `value.array-mixed` | Writes the integers of a number array as decimals: `[1, 2.5]` becomes `[1.0, 2.5]` | nothing |
| `value.string-unquoted`, `value.string-backticked` | Writes the string in double quotes | nothing |
| `value.tag-unknown` | Nothing: the intended tag is unknown, so the error is annotated | nothing |
| `value.tag-content` | Nothing: the intended value is unknown, so the error is annotated | nothing |

A correction that needs a choice is applied only when you give it, and then to every occurrence in the
file; relationships that need different types need hand edits. When a fix reveals another (a direction,
then a type), `fix` repeats until nothing more applies. Errors it cannot fix, such as syntax errors,
annotations and ranges, are listed against the new file with their new line numbers, and each gets a comment
above its line in the new file:

```gram
// relate-gram: error[value.range]: the range `1..2` has no Cypher type; write the bounds as separate properties
(c {r: 1..2})
```

The comment is harmless (the loader ignores comments), the next run of `fix` replaces it, and
`--no-annotate` leaves it out. If you re-run `fix` with more options after seeing the errors, add `--force`
to replace the earlier output.

Other ways to write the result: `-o FILE` (or `-o -` for standard output), and `--in-place`, which
replaces your file after copying it to `FILE.orig`.

### Finding elements: `match`

`relate-gram match PATTERN INPUT...` prints the nodes and relationships that match a pattern, as gram, from
files, `-` and directories read as one graph. No database is used. A pattern is gram:

| Pattern | Finds |
|---|---|
| `(:Person {city: "London"})` | nodes with that label and that value |
| `()-[:KNOWS]->()` | relationships of that type, with their end nodes |
| `()-[{since: 1840}]-()` | relationships with that property, in either direction |
| `(a)-->(a)` | self-loops: an identifier in a pattern is a variable |

Matching is that of Cypher's `MATCH`: every label and property must be there; `1` equals `1.0`; a string
equals one with a text tag; a string is never equal to a number or a typed value. `--id ID` selects an element
by its identifier; `-e` and `-f` give several patterns, whose results are united.

Relationships are printed with both ends; `--empty-ends` prints a node that is only an end as `(ada {})`.
`-n` prints `file:line:column` and the identifier (a tab, newline, carriage return or backslash in it
written `\t`, `\n`, `\r`, `\\`), `-c` the number of elements, `-l` the files, `-q` nothing.

A file with duplicated or undefined elements is searched, and the problem reported. A file with any other
error is reported and not searched. A longer path, a header record, a bracket pattern, an annotation and a
two-headed arrow are not patterns (`match.pattern`, `rel.bidirectional` and the other codes of the table above).
Behaviour: [ADR-026](../design/adr/ADR-026-match-command.md).

## Exit status

One rule holds for every command of `relate-gram`: **0** is success and the answer yes, **1** means the command ran and the answer is no, and **2** means it could not do what was asked. A usage mistake, or trouble reading or writing, is 2 for every command.

| Command | 1 | 2 also when |
|---|---|---|
| `check` | errors found | |
| `fix` | errors remain | |
| `match` | nothing matches | a pattern or an input is refused, even when other inputs matched (`-q` with a match is 0) |
| `load`, `normalize`, `sum`, `merge`, `part`, `identify` | not used | the input is refused |
| `export` | not used | the database holds what cannot be written |

## Why so strict

A loaded database that quietly differs from its file cannot be trusted. Each rule above exists because
the alternative is to invent something the file does not say: a default relationship type, a direction
for an undirected arrow, a number from an octal literal. The reasons are in the ADRs, in
[`design/adr/`](../design/adr/) (ADR-001, 006, 007 and 008).

If a rejection is in your way, the error message is the shortest path to a file that loads. `relate-gram fix`
can apply many of the corrections for you (see above).

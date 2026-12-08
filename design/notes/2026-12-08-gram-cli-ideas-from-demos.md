# Ideas for the gram command, from the demos

Non-binding. Writing the demos in `demos/` (05 to 07 especially) showed what standard tools (`cat`, `sed`, `awk`) do well
with gram and where a feature in the `relate-gram` command would do better. Each idea names the demo that shows the gap.
None is decided; a decision would be an RFC and an ADR.

## 1. Joining files that have header records (demo 05)

`cat a.gram b.gram` works for files without a header record, because a gram file is a list of patterns. A file with a
record cannot be joined: two records are a syntax error. The same applies to a file that does not end in a newline,
which `cat` joins to the next line (it parses, but only by luck of the grammar).

- A `relate-gram cat FILE...` (or `merge`) that writes one valid file: ensures newlines, and says what to do with
  records (keep the first, drop all, or merge keys and report conflicts).
- `load a.gram b.gram` loads files one after another, each in its own transaction. A reference to an element defined in a
  later file makes a placeholder and a warning (`id.reference-only`). Loading all the files as one unit, resolving
  references across them, would remove the warning and make the order irrelevant.

## 2. Importing JSON and JSON Lines (demo 06)

A shallow JSON object is a gram record or, wrapped in `(:Label ...)`, a node, with one `sed`. The gaps are the
parts of JSON that gram does not have:

- `null`: gram has none, and the bare word `null` loads as the *string* "null". An importer should drop the key (or
  fail) by an explicit option.
- Numbers with an exponent (`1e3`) are a syntax error; an importer can write `1000.0`.
- Nested objects and arrays of objects (`value.map`): flatten into dotted keys (`address.city`), or become a node
  and a relationship (`(:Person)-[:HAS_ADDRESS]->(:Address)`), by option.
- Identity: `--id-key id` to use a field as the gram identifier.

Sketch: `relate-gram import json FILE --label Person [--id-key id] [--nulls drop|error] [--nested flatten|node]`, writing gram.

## 3. Importing CSV (demo 07)

Rows to nodes and a join table to relationships is a few lines of awk until quoting, types and identity arrive:

- RFC 4180 quoting (commas, quotes, line breaks inside fields).
- Types by column: `born:int`, `since:date`, `score:float`, default string. Today a bad cell such as `unknown` in a number
  column is written as a bare word and becomes a string without any error.
- Identity across tables: prefixes so `1` as a person and `1` as a project do not collide.
- Relationships from a join table (two foreign-key columns, a type, optional properties) or from a foreign-key column.

Sketch: a mapping, itself written as gram, that names the files, labels, id columns, column types and relationship
sources; `relate-gram import csv --map mapping.gram`. The converter writes gram, and `check` and `load` stay the strict
gate (the importer may be lenient on input; the output is always strict gram).

## 4. Seeing what becomes of the values (demo 04)

Which Relate type each property gets, and what export writes back, needed a script. An `inspect` or
`check --types` that prints, per label and key, the Relate type and notes (a dropped tag, a normalized hex literal)
would answer "what will happen to my data" without loading it.

## 5. Warning on bare words that look like something else (demos 06, 07)

A bare word is a string, so `active: null`, `born: unknown`, `x: NaN` load quietly as strings. An optional lint, in `check`,
for bare-word values that read as `null`, `nan`, `inf`, `none`, or that are all digits after a sign, would
catch the common conversion mistakes. It would stay a warning, since the string is what gram means.

## 6. The header record as data (demo 06)

A renamed JSON file is a gram file whose record says nothing the load keeps (`file.record-not-stored`). The loading of
record properties as a `Graph` node is already planned (RFC-003, ADR-005); the demos suggest an option to read a
record as the properties of one node (`--record-as-node LABEL`) for single-object JSON files.

## Where these could live

Candidates: subcommands of `relate-gram` (they write gram and reuse the checker), or a separate crate with the same
`check` as its gate. The Python and TypeScript packages would offer the same through their own readers if the
conversions are written once as a mapping format rather than as code.

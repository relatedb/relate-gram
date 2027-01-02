# Five-minute quickstart

You have a gram file and want its graph in Relate. This uses the `relate-gram` command and Relate's own
`relate` command; you need neither Rust code nor Cypher to load.

## 1. Build the command

```bash
git clone --recurse-submodules https://github.com/relatedb/relate-gram
cd relate-gram
cargo build --release          # the command is target/release/relate-gram
```

## 2. Write a gram file

`people.gram`:

```gram
(ada:Person {name: "Ada", born: 1815})
(grace:Person {name: "Grace", born: 1906})
(alan:Person {name: "Alan"})
(ada)-[k1:KNOWS {since: 1840}]->(grace)
(alan)-[k2:KNOWS]->(ada)
```

Every relationship needs a type and a direction (`-[k1:KNOWS]->`); see
[what is supported](supported-gram.md). The `ada`, `k1` and similar names are identifiers: they let other
lines refer to an element, and they are how a later load recognizes it.

## 3. Check it

```bash
relate-gram check people.gram
# checked 1 file(s): 0 error(s), 0 warning(s)
```

`check` reads the file and reports every problem with the line, a marker under the text, and what to
write instead, without touching a database. Try breaking the file (replace a relationship with `(ada)-->(grace)`) and run it
again:

```
error[rel.no-type]: a relationship needs a type; write one, for example `-[:KNOWS]->`
 --> people.gram:4:6
  |
4 | (ada)-->(grace)
  |      ^^^
```

(Put the line back before you go on.)

A graph kept as several files, or the result of a git merge, can be checked as one graph:

```bash
relate-gram check --join graph/        # every *.gram file below graph/, as one graph
```

A reference to a node that no file defines is an error here. A single file checked alone does not report it, and
loading that file creates an empty node, with a warning (see
[supported gram](supported-gram.md#checking-files-as-one-graph)).

## 4. Load it

```bash
relate-gram load people.gram --db ./people
# people.gram: 3 node(s) and 2 relationship(s) created, 0 and 0 updated
```

`./people` is a Relate database directory; it is created if it does not exist. A load either completes
or changes nothing.

## 5. Query it

With the [`relate` command](https://relatedb.ai/):

```bash
relate query --database ./people \
  "MATCH (a)-[r]->(b) RETURN a.name AS from, type(r) AS rel, b.name AS to"
# rows[2]{from,rel,to}:
#   Ada,KNOWS,Grace
#   Alan,KNOWS,Ada
```

## 6. Edit and reload

Change a property in `people.gram` and load it into the same database. Elements with an identifier
(`ada`, `grace`, `alan`, `k1`, `k2`) are matched to the stored ones, so nothing is duplicated and your
edit is applied:

```bash
relate-gram load people.gram --db ./people
# people.gram: 0 node(s) and 0 relationship(s) created, 3 and 2 updated
```

An element written without an identifier cannot be recognized, so it is created again on every load.
`load` says how many such elements it loaded.

## 7. Write it back out

```bash
relate-gram export --db ./people > people-out.gram
```

A graph kept in git is better written in the multiline form (one property per line, in a fixed order), so that two
edits to one element merge cleanly:

```bash
relate-gram normalize --format multiline people.gram > people-multiline.gram
relate-gram check --format multiline people-multiline.gram    # reports a file that has drifted from it
relate-gram normalize --lines people.gram              # one element per line, for grep and other line tools
```

Exports are deterministic: the same database always gives the same text.

A string is written in double or single quotes. A file that writes `name: Ada` or ``name: `Ada` `` is
converted once with `normalize`, which changes nothing else:

```bash
relate-gram normalize loose.gram -o data.gram
```

## 8. Keep a graph in git as a directory

For a graph that several people edit, write it as a directory of partition files. Every element needs an
identifier, and a relationship's is its start node's identifier, a `~` and a suffix (`` `ada~k1` ``). The names
`k1` and `k2` above do not have that form, so rename the elements first:

```bash
relate-gram export --db ./people -o stored.gram
relate-gram identify stored.gram --all                           # new identifiers in that form (see section 9)
relate-gram part stored.gram --files 16 -o people-graph          # a root file and multiline partition files
relate-gram check people-graph                                   # the directory is one graph
relate-gram load people-graph --db ./copy                        # and loads as one
```

Renamed elements are new ones to a database that already holds the graph, so load the directory into a new
database, as here. A database whose identifiers already have that form is written in one step, with
`relate-gram export --db PATH --dir DIR`.

Commit the directory. Two branches that edit different elements merge with plain git, and `check people-graph`
on the result reports anything a merge left in the wrong file (see
[supported gram](supported-gram.md#layout-directories)).

## 9. Name new elements with `identify`

Writers do not choose identifiers. Write an element with none, and let the command name it:

```bash
relate-gram export --db ./people -o graph.gram         # sequential identifiers: n0, r0, ...
relate-gram identify graph.gram --all --mapping old.tsv  # one scheme for every element; old.tsv keeps the old ones
echo '(:Memory {text: "a new note"})' >> graph.gram
relate-gram identify graph.gram                        # names only the new element, under your writer prefix
relate-gram check --join --require-ids graph.gram      # every element has an identifier
```

The first run that needs a prefix draws one (`w` and ten characters) and records it, with a counter, in
`relate-gram/writer` in your configuration directory. Two writers have two prefixes, so their new elements never
collide when branches merge. On a layout directory (`identify people-graph`) each element is also written to the
file its identifier selects. See [supported gram](supported-gram.md#naming-elements-identify).

## 10. Combine and divide graphs

```bash
relate-gram sum a.gram b.gram -o both.gram     # keep everything; rename identifiers that collide
relate-gram merge a.gram b.gram -o one.gram    # one element per identifier; later values win
relate-gram part graph.gram -o graph-dir       # a layout directory, with no database
```

`part` accepts any identifiers, but `check` and `load` take the directory only when they have the form of
section 8. See [supported gram](supported-gram.md#combining-and-dividing-graphs-sum-merge-part).

## 11. Find elements with `match`

```bash
relate-gram match '(:Person {city: "London"})' people.gram   # these nodes, as gram
relate-gram match '()-[:KNOWS]->()' graph-dir                # relationships with both ends
relate-gram match -n --id ada *.gram                         # where `ada` is written
```

A pattern is one node, or one relationship with its two ends, matched as Cypher's `MATCH` would. No database
is used. Exit status is 0 for a match, 1 for none and 2 for a refused pattern or input. See
[supported gram](supported-gram.md#finding-elements-match).

## Where next

- [What is supported, and why](supported-gram.md): every construct that is rejected, its error code,
  and what to write instead.
- `relate-gram --help` lists the options (identity properties, identifier modes, extensions).
- The library is `relate_gram::{check, load, export}`; see the [README](../README.md).

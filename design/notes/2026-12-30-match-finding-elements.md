# `match`: finding elements in gram, alone, in pipelines and inside other commands

Status: exploration, binds no decision. Written 2026-12-30.

relate-gram keeps a property graph as gram text, and its commands check, load, rewrite, combine and divide that text. None of them finds anything in it. This note explores a `match` command, which stands to a gram graph as `grep` stands to lines of text: it finds elements by a pattern and says what and where they are. It looks at three uses: on its own, in a pipeline with shell tools and with graph-aware commands, and as a pattern-search ability that other commands take on. It collects use cases and open questions and picks no design.

The name is `match` and not `select`: it is what Cypher calls finding by pattern, and the command is meant to find and locate, as `grep` does, and not only to cut out a subset.

In the examples, `PATTERN` stands for a pattern whose language is not chosen (section 5.1). Everything under "Today" was run on 2026-12-30 with a release build of `473f2d3`. Everything else is a proposal.

## 1. The fixture

```
(ada:Person {name: "Ada", born: 1815, city: "London"})
(adam:PersonAlias {name: "Adam", note: "cousin of ada"})
(grace:Person {name: "Grace", born: 1906, city: "New York"})
(cy:Person {name: "Cy", born: 1990, city: "London"})
(engine:Project {name: "Engine", city: "London"})
(ada)-[`ada~k1`:KNOWS {since: 1840}]->(grace)
(grace)-[`grace~k1`:KNOWS]->(cy)
(ada)-[`ada~w1`:WORKS_ON]->(engine)
(cy)-[`cy~w1`:WORKS_ON]->(engine)
```

`g.gram` holds it as written. `s.gram` is the stream (`normalize --lines`), one element per line. `m.gram` is the multiline form (`normalize --format multiline`), one property per line. `dir/` is a layout directory (`part g.gram --files 4 -o dir`).

## 2. Today

### 2.1 Line tools

The stream form carries line tools a long way. `grep London s.gram` returns the three elements in London, whole, and they are a valid graph. Where it goes wrong:

| Wanted | Command | What happens |
|---|---|---|
| the element `ada` | `grep -n ada s.gram` | 4 lines: `ada`, `adam` (whose note mentions ada) and two relationships |
| people | `grep -n ':Person' s.gram` | also returns `adam:PersonAlias` |
| who lives in London | `grep -n London m.gram` | `city: London,` three times, and no element |
| the same, in a layout directory | `grep -rn London dir` | a file and line of each property, and no element |
| who works on something | `grep WORKS_ON s.gram` | two relationships whose end nodes are not there |
| people in London who work on a project | none with one `grep` | the condition spans a node, a relationship and a second node |

`-w` and tighter regular expressions repair some rows, at the price of knowing how the writer quotes and orders things.

A selection that is not closed (some reference has no definition in it) passes a plain check. Only the join check reports it:

```
$ grep WORKS_ON s.gram > w.gram
$ relate-gram check w.gram
checked 1 file(s): 0 error(s), 0 warning(s)
$ relate-gram check --join w.gram
error[id.undefined-reference]: `ada` is referenced but no input defines it; ...
checked 1 file(s): 3 error(s), 0 warning(s)
```

### 2.2 Through the database

`load` and then Cypher answers the structural questions exactly:

```
$ relate-gram load g.gram --db db
$ relate -d db "MATCH (p:Person)-[r:WORKS_ON]->(x) WHERE p.city='London' RETURN p, r, x"
```

What it does not give:

- **Where.** Results carry database ids and, for identified elements, `@id`. They carry no file or line.
- **Gram.** The result is rows. Getting a graph back means exporting the database, not the matches.
- **The files as they are.** The files must load first, so a file with a problem cannot be searched, and the database has to be kept in step with the files.

So the gap is not expressiveness, which Cypher has in full. It is searching the files themselves and answering in their terms: gram and positions.

## 3. Standalone use

`match PATTERN INPUT...`, with inputs as for `check --join`: files, `-` and layout directories.

### 3.1 What a match can give back

`grep` has one kind of answer, a line, and flags that reduce it. A graph match has more:

| Answer | `grep` analogue | Use |
|---|---|---|
| where each matched element is defined: file, line, column, id | `-n`, `-H` | open it in an editor; review comments; CI annotations |
| the matched elements, as gram | default output | read them; feed another command |
| only the identifiers | `-o` | `xargs`, shell loops |
| the matched elements with their surroundings | `-C N` | context: end nodes, or neighbours to a depth |
| each place an element is referred to | `-n` on a symbol | what would a rename or delete touch |
| a count | `-c` | metrics, assertions |
| which inputs hold a match | `-l`, `-L` | which partition files to edit |
| nothing but the exit status | `-q` | tests in scripts |
| one row per match, a value per variable | none; Cypher's rows | paths, joins, reports as JSON Lines or CSV |

The last row is where `match` stops being like `grep`. A pattern with a relationship matches a combination of elements, and one element may take part in several matches. Whether `match` answers with a set of elements (a subgraph) or a list of bindings (rows) affects every flag above it.

### 3.2 Use cases

- **Locate.** Where is `ada` defined, in a directory of 4,096 partition files? Which lines refer to it?
- **Look up.** Show the whole element for an identifier that appeared in a diagnostic, a diff or a merge conflict.
- **Explore.** What labels like this exist; who is connected to this node; show me five.
- **Impact.** Before renaming or deleting an element, list what refers to it.
- **Audit and assert.** No `Person` without a `name`; no `WORKS_ON` that ends at anything but a `Project`. A match is a violation, and the exit status fails the build.
- **Triage.** Find elements in a file that does not load: after a bad merge, a duplicate definition is exactly what a person wants to see. This depends on how much of a broken file `match` will read (section 5.7).
- **Agent context.** Give an agent the neighbourhood of its task as a small gram file instead of the whole graph.

Exit status needs a choice. `grep` uses 0 for a match, 1 for none and 2 for trouble. ADR-009 gives 1 to a file with errors and 2 to usage and reading or writing trouble, so "no match" and "bad file" would share 1 unless `match` departs from one convention or the other.

## 4. Pipelines and embedding

### 4.1 With shell tools

```
relate-gram match PATTERN -o ids g.gram | wc -l
relate-gram match PATTERN -l dir | xargs $EDITOR
relate-gram match PATTERN -n dir                      # file:line:column, for an editor's quickfix list
relate-gram match PATTERN --lines g.gram | sort
git diff --name-only main | xargs relate-gram match PATTERN -n
relate-gram match PATTERN -q g.gram || echo "none"
```

The other direction matters too: `cat`, `git show REV:FILE` and a generator should be able to feed `match` on standard input.

### 4.2 With graph-aware commands

A match written as gram is input to every other command:

```
relate-gram match PATTERN g.gram | relate-gram load - --db slice        # query a slice
relate-gram match PATTERN g.gram | relate-gram match PATTERN2 -        # narrow, as grep | grep
relate-gram match PATTERN dir -o slice.gram                             # take a slice,
relate-gram merge dir slice.gram                                        #   edit it, merge it back
relate-gram match PATTERN a.gram b.gram | relate-gram sum - other.gram
relate-gram match PATTERN g.gram | relate-gram part - -o slice-dir
```

Three things these depend on:

- **Closure.** `sum` and `part` need closed inputs; `merge` accepts open ones. A whole match is closed (section 5.1), but emitting only its relationships is not. The choices are to close by default by adding end nodes, to close on request, or to write references and let the reader decide. Added end nodes need to be told apart from matched ones, or a second `match` in the pipeline counts them.
- **Whole or bare definitions.** An end node added for closure can be written with its labels and properties, or as `(ada {})`. The first is informative; under `merge`, later values replace earlier ones, so a stale slice merged back overwrites newer work. The second defines an empty node, which is harmless to `merge` and misleading to read.
- **Edit and merge back.** `merge` cannot express removal (ADR-024, section 2.3): a property deleted from a slice comes back from the original. Deletion needs `patch`, `delete` or something like them.

### 4.3 Inside other commands

The embedded form is one pattern option, spelled `--match PATTERN` here, that tells a command which elements it acts on, much as `find` expressions scope `-exec`, or a `sed` address scopes a substitution.

| Command | With `--match`, it would | What has to be decided |
|---|---|---|
| `export` | write only the matching part of a database | match in the database (Cypher) or on the exported text; the two must agree. In the database, section 5.5 applies |
| `normalize` | rewrite only the matching elements to the output | this is `match` again; is the option redundant here |
| `load`, `import` | load only matching elements | relationships whose ends were not matched |
| `check` | report diagnostics only for matching elements, or require that nothing matches | two different meanings; team rules suggest the second (`--forbid`) |
| `fix` | fix only matching elements | a file that needs fixing may not be matchable |
| `identify` | give identifiers only to matching anonymous elements | anonymous elements are what it targets, and they have no id to report |
| `sum`, `merge` | combine only matching elements of an input | one pattern for all inputs, or one per input |
| `part` | cut by pattern instead of by hash | a pattern gives overlapping or incomplete parts; `merge(part(A)) = A` needs a remainder |
| future `rename`, `delete`, `project` | name what to change | the main reason to want one shared pattern language |
| future `diff`, `log` | limit the comparison or history to matches | an element that matches on one side only |

Some of these are the same as `match ... | command`. Embedding earns its place where the pipe cannot do the job: where the command changes the matched elements **in place** and must write the unmatched ones too (`fix`, `identify`, `rename`, `delete`), or where the match happens in a different store (`export`).

Under either form, the reusable part is inside the crate: a function from a pattern and a graph to a set of bindings with source positions, which `match` prints and other commands consume.

## 5. Open questions

### 5.1 The pattern language

The candidates differ less in how a simple search looks than in four things underneath: what an identifier in a pattern means, where predicates go, whether absence can be asked for, and whether a second parser is needed.

#### The same searches in each family

Written before the direction and scope further down; the last row and the predicate spellings are now out of scope.

| Search | gram template | Cypher pattern | flags | selector |
|---|---|---|---|---|
| people in London | `(:Person {city: "London"})` | `(:Person {city: "London"})` | `--label Person --prop city=London` | `Person[city=London]` |
| the element `ada` | `(ada)`, if identifiers are literal | `` ({`@id`: "ada"}) `` | `--id ada` | `#ada` |
| born after 1900, works on something | needs an extension (below) | `(p:Person)-[:WORKS_ON]->() WHERE p.born > 1900` | `--label Person --where 'born>1900' --out WORKS_ON` | `Person[born>1900] -WORKS_ON-> *` |
| a person with no name | needs an extension | `(p:Person) WHERE p.name IS NULL` | `--label Person --no-prop name` | `Person:not([name])` |
| what refers to `ada` | `()-[]->(ada)` and `(ada)-[]->()` | `({`@id`: "ada"})-[]-()` | `--refs ada` | `#ada -- *` |
| two people on one project | `(a:Person)-[:WORKS_ON]->(x) (b:Person)-[:WORKS_ON]->(x)` | `(a:Person)-[:WORKS_ON]->(x)<-[:WORKS_ON]-(b:Person)` | not without a language inside a flag | `Person -WORKS_ON-> * <-WORKS_ON- Person` |

The selector spellings are invented for this table, after CSS and `jq`. A fifth family, after structural search tools such as `ast-grep` and `semgrep`, is "the data notation with marked holes"; for gram it is the first column plus a convention for holes.

#### How far gram itself reaches

Tried with `gram lint` (0.8.0) on 2026-12-31.

| Spelling | Parses as gram | What it could mean |
|---|---|---|
| `(p:Person {city: "London"})-[:WORKS_ON]->(:Project)` | yes | a path template |
| `()-[:KNOWS]-()` | yes (the data profile refuses it) | either direction |
| `{born: 1800..1900}` | yes (the data profile refuses it) | a bounded range |
| `{born: 1900..}` | no | an open range |
| `(_p:Person)`, `` (`?p`:Person) `` | yes | a variable, by convention |
| `(?p:Person)`, `($p:Person)`, `{name: $name}` | no | marked variables and parameters |
| `{name: _}` | yes, as the string `_` | "any value" would change what a value means |
| `` {born: gt`1900`} `` | yes | a predicate on one property, as a tagged value |
| `@where("p.born > 1900") (p:Person)`, `@without("name") (:Person)` | yes, as annotations | predicates and absence on the pattern that follows |
| two paths sharing an identifier | yes | a join |
| `:Person\|Project`, `:!Person` | no | label alternatives and negation |
| `-[:KNOWS*1..3]->` | no | variable-length paths |
| `WHERE` after a pattern, `,` between paths | no | Cypher's forms |

So gram can carry templates and joins as it is, and predicates if tags or annotations are given a meaning in patterns. Such a pattern is valid gram but its meaning is ours, and `@where("...")` holds a second language inside a string. Label alternatives and variable-length paths need either more convention or a grammar change, which belongs to tree-sitter-gram.

#### The choices underneath

**What an identifier means.** In data, `ada` names an element. In a Cypher pattern, `ada` is a variable.

| Rule | Lookup by id | Joins | Cost |
|---|---|---|---|
| every identifier is literal | `(ada)` | none, unless the named element exists | cannot say "the same project" |
| every identifier is a variable | by the `@id` key or a separate argument | `x` used twice | a bare `(ada)` matches every node |
| variables are marked (`?x` or `_x`) | `(ada)` | `` `?x` `` used twice | a convention to learn; an element really named so needs an escape |

**A line copied from the file finds itself** (decided in discussion, 2026-12-31). All three rules can meet this. With identifiers as variables, the copied line's labels and properties still describe its own element, so that element is always among the matches, along with any other that has at least the same labels and properties. The rule then decides not whether the copy finds itself but how much else it finds:

| Copied line | Identifiers literal | Identifiers variables |
|---|---|---|
| `(ada:Person {born: 1815, city: London, name: Ada})` | `ada`, if it still has these | every person with these values, `ada` among them |
| `(ada)` | `ada` | every node |
| `(ada)-[`ada~k1`:KNOWS {since: 1840}]->(grace)` | that relationship | every `KNOWS` since 1840, between any two nodes: a stream line writes its end nodes bare |
| the lines for `ada`, `grace` and the relationship, together | those three | every such pair so related: copying more lines narrows the match |

The guarantee under variables holds only while matching asks for "at least": listed labels present, listed properties equal, and values comparing equal to themselves. It comes from the labels and properties and not from the identifier, so a line copied before the element was edited no longer finds it. If the identifier itself is to set a floor (that element is always returned, and labels and properties add others), that is a further rule, a union, which none of the three has by itself. A variant ranks the element with the written identifier first.

**Where predicates go.** In the pattern (tags, or `WHERE`), beside it (`--where`, repeatable), or nowhere, leaving comparison to Cypher after a `load`. Each needs comparison rules across integer, float, string and typed values that agree with Relate's.

**Absence.** "No `name`" is a property test. "A person who works on nothing" is a missing path, which no template can show by itself. It needs `WHERE NOT`, or set arithmetic between two matches (`comm` on their ids), which `-v` alone does not give.

**Which parser.** A gram template reuses the reader the crate already has. Cypher and selectors need a new one, in each language package that offers `match`. Whether Relate's Cypher parser can be used through its public interface has not been checked (Constitution V).

#### Direction: Cypher's matching, our results (2026-12-31)

From discussion, not yet an ADR:

- `match` sits between `grep` and full Cypher.
- What a pattern matches is what Cypher would match. A copied line finds itself **and more**, so identifiers are variables.
- Where `match` may differ from a Cypher statement is in what it emits.

What follows, checked on the fixture database with the `relate` 1.6.0 command (the crate links 1.7, not checked):

| Cypher behaviour | On the fixture | Consequence for `match` |
|---|---|---|
| an identifier is a variable | `(ada)` matches all 5 nodes; the `ada~k1` line matches both `KNOWS` | lookup by id needs its own form, outside the pattern |
| labels and properties are "at least" | `{born: 1815.0}` matches `born: 1815` | a copied line finds itself |
| `null` equals nothing | `{name: null}` matches nothing | gram reads bare `null` as a string; patterns have to choose, and warn |

**Spelling is not semantics.** The stream writes strings bare (`city: London`), and Cypher reads a bare `London` as a variable: `MATCH (p:Person {city: London})` fails with `UndefinedVariable`. A copied line can only find itself if values inside `{...}` are read as gram reads them: bare words, backticked names, tagged values. So the direction is gram's spelling with Cypher's meaning wherever the two share a form. What gram lacks (`WHERE`, label alternatives, variable length) is outside the scope below.

**What may be emitted.** The matched elements (every element bound by any position of the pattern, each once), their locations or ids, a count, or the files. All are reductions of the same set of matches, with no `RETURN`, ordering or aggregation language. Because a relationship pattern always has its two node positions, the whole-match subgraph is **closed** by construction. Closure is a question again only if a flag emits some positions and not others.

#### Scope: element-sized patterns (2026-12-31)

Also from discussion. A pattern is one node, or one relationship with its two ends. There is no longer path, no variable length or quantified path, and no `WHERE`, `RETURN` or other clause: those are Cypher's territory. This settles the three sizes considered before (patterns only, plus `WHERE`, plus missing paths) as the first.

| Pattern | Gives |
|---|---|
| `()` | every node, and no relationship: a fully disconnected graph |
| `()-[]->()` | every relationship with its ends: the connected part of the graph, without isolated nodes |
| `()-[:KNOWS]->()` | every `KNOWS` with its ends |
| `(:Person {name: "Ada"})-->()` | the outgoing neighbourhood of each matching node |
| `(:Person {name: "Ada"})--()` | the neighbourhood in both directions |

As in Cypher, a node with no relationship in the asked direction does not match a relationship pattern, so "this node and whatever surrounds it" takes two patterns, `(...)` and `(...)--()`. The undirected form parses as gram; the data profile refuses it, and patterns would accept it, as Cypher does (on the fixture `--` gives 8 rows where `-->` gives 4).

**Several patterns mean "any of these"** (decided 2026-12-31), as with `grep -e`, however they arrive: repeated `-e`, a pasted block or a `-f` file. Each top-level gram pattern is a `MATCH` of its own, and the results are united, each element once. The unit is the pattern and not the line, so an element pasted in the multiline form, which spans several lines, is still one pattern. This differs from pasting the same paths into one Cypher `MATCH`, which would mean "all of these". A join ("two people on one project") is out of reach, which fits the scope.

#### Opt-in predicates from gram's values

Simple patterns match as Cypher does; only the shape of the result differs. Gram's extended values may add range and regular-expression tests, **only on request**, so that a pattern that is not compatible with Cypher says so. A candidate spelling for the request is the existing `--extension NAME` (ADR-019). What gram offers, tried with `gram lint` 0.8.0:

| Spelling | Parses | Note |
|---|---|---|
| `{born: 1800..1900}`, `{score: 1.5..2.5}` | yes | numbers only |
| `{born: 1800...}`, `{born: ...1900}` | yes | one end open, written with three dots |
| `` {born: date`1900-01-01`..date`2000-01-01`} `` | no | no ranges of dates or strings |
| `` {name: re`^Ada`} `` | yes | a tagged string; `re` is a name we would choose |
| `{name: /^Ada/}` | no | |

A range is unambiguous, since the data profile refuses ranges and no stored value is one. A tag is not: `` re`^Ada` `` can appear in a data file, where loading drops the unknown tag and keeps the string (ADR-006), while `normalize` keeps the tag in the text. So a copied line can carry it. Without the opt-in it should read as loading reads it, as the string; with the opt-in it becomes a test, and such a line may no longer find itself. To decide with it: whether range ends are included, the regular-expression dialect (Cypher's `=~` matches the whole string; `grep` matches a part of it), and what a range without the opt-in reports.

#### Command-line concerns

- **Quoting.** Patterns need single quotes in a shell. Inside double quotes, the backticks of `` `ada~k1` `` run a command and `$x` expands to nothing. A syntax whose common cases need neither is easier to script.
- **Several patterns and pattern files.** `grep` has `-e`, repeated, for "any of these", and `-f FILE`. Both mean "any of these" (see "Several patterns" above).
- **Short forms.** A lookup by id is likely the commonest call. With identifiers as variables it needs a form that is not a pattern, such as `match --id ada FILE` or a bare word `match ada FILE`, distinct from `(ada)`.

#### Questions to answer in turn

1. Must a line copied from a data file find itself? *Yes* (2026-12-31). And not only itself (2026-12-31): see "Direction" below.
2. Which searches must `match` do without a database: properties and paths only, or comparisons and absence too?
3. Is it important that patterns are gram, or that they mean what Cypher means? *Both* (2026-12-31): Cypher's meaning, and gram's spelling where the two share a form.
4. May a first version be a subset that can grow without changing what earlier patterns mean? Following Cypher makes this possible.

Question 4 matters for every family. Reading identifiers as literal and later making them variables, or reading `_` as a string and later as a wildcard, would change old scripts.

### 5.2 Bindings or a subgraph

See section 3.1. A subgraph composes with the other commands. Rows answer "which pairs", which a subgraph loses. Offering both is possible; which is the default decides what the pipelines in section 4 mean.

### 5.3 Anonymous elements

They can be matched and located by file and position, and written out as gram. They have no identifier for `-o ids`, and `merge` never combines them, so a slice holding one, merged back, duplicates it.

### 5.4 Own matcher or the database

| Option | Gives | Costs |
|---|---|---|
| a matcher over the crate's own model of the files | positions; no database; same footing as `sum`, `merge` and `part` | a second definition of matching beside Cypher; path search and its performance are ours |
| load into an in-memory Relate and query it | Cypher's meaning and engine | mapping results back to positions (anonymous elements need a hidden key); files must load; a load on every call; a query built from the pattern (section 5.5) |
| both, by pattern kind | simple patterns stay textual | two behaviours to keep equal |

With element-sized patterns (section 5.1) a matcher of our own is one pass over the elements and a lookup of each relationship's ends, with no path search, which lowers the first option's cost.

The Python and TypeScript packages port the text commands. A matcher of our own is a third thing to keep equal across three languages, which bears on the shared-core question (SPIKE-022).

### 5.5 Patterns as untrusted input

RFC-010 section 5.7 now states the requirements on patterns, and section 5.5 there the limits on regular expressions. They go further than this section: labels, types and property names are passed as parameters. That section also shows why pattern text cannot be pasted into Cypher: the two disagree about backquote escaping. Where the two differ, the RFC holds.

A pattern may come from a script, a CI configuration or an agent that copied it from somewhere else. Where `match` or `export --match` runs against a database, a pattern pasted into query text could close the intended clause and add another, such as a `DETACH DELETE` against the user's store. So this is a requirement on any design, whichever pattern language is chosen, and not an open question:

- **Parse, then build.** The pattern string is parsed completely into a syntax tree under a grammar that admits only matching constructs. Anything left over, and anything that writes, calls a procedure or starts another statement, is a usage error. The query is generated from the tree. No part of the pattern string is concatenated into it, and there is no raw Cypher pass-through, `--where` included.
- **Values are parameters.** Every literal in a pattern is bound as a query parameter (`query_with_params`, which `load` already uses).
- **Names are checked and quoted.** Cypher takes no parameter for a label, relationship type or property key written in a pattern. Each comes from the tree and is quoted by the crate's `cypher_name`, which doubles backticks and rejects NUL. A variable name from a pattern is not copied: the generator names its own.
- **Bounds.** Path length, nesting and pattern size have limits, so a short pattern cannot ask for unbounded work.
- **Read only.** `match` changes nothing in a database it reads, and tests include hostile patterns (backticks, quotes, comment markers, statement separators) in every position.

A matcher over the crate's own model builds no query, but still needs the strict parse and the bounds. A user who wants free Cypher has `relate` itself.

### 5.6 Scale

At about 100,000 elements a full read per call is the current cost of every command. A lookup by identifier in a layout directory can read one partition file, since the file follows from the identifier (ADR-022). Finding references to a node cannot: they may be in any partition. An index would be a derived file, which RFC-009 keeps out of the committed directory.

### 5.7 Broken input

`grep` reads anything. `match` could require input that passes `check`, or accept whatever parses and report what it skipped. The triage use case needs the second.

### 5.8 Other

- What order results come in: identifier order (stable, as `normalize`) or input order (as `grep`).
- Whether output is a view of the source text (comments and layout kept, as `grep` does) or rewritten in the stream or multiline form (ADR-021).
- Annotations, with the `annotations` extension (ADR-019): matched, carried, or refused as the composition commands do.
- What an inverted match (`-v`) means when the pattern is a path: elements in no match is one reading.

## 6. Possible next steps

- A problem demo (`demos/NN-match-without-tools/`) pinning the rows of section 2.1.
- A spike on section 5.4: time and code size for locating path matches with each option at 100,000 elements.
- An RFC, once the pattern language and the form of the answer (5.1, 5.2) have been talked through.

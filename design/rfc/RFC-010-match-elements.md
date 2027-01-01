---
id: RFC-010
title: Finding Elements in Gram
status: review
created: 2026-12-31
adrs: [ADR-025, ADR-026]
---

# RFC-010: Finding Elements in Gram

## 1. Summary

A property graph kept as text can be read and edited with ordinary tools, but not searched well with them. `grep` finds lines, and a graph is made of elements: nodes with labels and properties, and relationships that join two nodes. A search for elements needs to know where one starts and ends, which text is a label and which a string, and which nodes a relationship connects.

The claim is that a useful search sits between `grep` and a database query. Its patterns are the smallest shapes of the Cypher query language, one node or one relationship with its two ends, written in gram, the text notation the graph is already kept in. They match what Cypher would match. What differs from a query is the answer: the elements themselves and where they are, not rows of values.

The command is `match`, part of relate-gram, a tool that loads gram into the embedded graph database Relate, checks it and rewrites it. This RFC covers what `match` accepts, what it matches and what it can answer with, and leaves the details of that answer open.

## 2. Problem / Motivation

Take a small graph, written one element per line:

```
(ada:Person {born: 1815, city: "London", name: "Ada"})
(adam:PersonAlias {name: "Adam", note: "cousin of ada"})
(ada)-[`ada~k1`:KNOWS {since: 1840}]->(grace)
```

(and more lines like these). Line tools do part of the job: `grep London` returns whole elements. They fail where the structure matters.

| Wanted | Command | What happens |
|---|---|---|
| the element `ada` | `grep ada` | also `adam`, whose note mentions ada, and every relationship of `ada` |
| people | `grep ':Person'` | also `adam:PersonAlias` |
| who works on something | `grep WORKS_ON` | relationships whose end nodes are missing from the output |

In the form meant for committing to git, with one property per line, `grep London` returns `city: "London",` and no element at all.

Output cut out this way is also unsafe to reuse. The relationships from the third row pass a check of that file alone, and fail only when a check asks that every reference be defined.

Loading the graph into a database and querying it answers these questions exactly. It does not say which file and line an element is on, returns rows and not gram, and needs the files to load first and the database to be kept in step with them.

The cost falls on anyone working in the files: finding one element among thousands spread over many files, listing what refers to a node before renaming or deleting it, asserting a rule in a build, or handing an agent the part of a graph that concerns its task.

## 3. Goals

3.1. Find nodes and relationships by label, type and property values, and by what a relationship joins, directly in gram files.

3.2. **Mean what Cypher means.** A pattern without opted-in extensions (3.7) matches exactly what the same pattern matches in Cypher. A user who knows one knows the other, and a later, larger pattern language can grow from this one without changing what existing patterns match.

3.3. **A copied element finds itself.** An element's definition, pasted as a pattern from a file that follows the data rules (5.2), matches that element, along with any other that fits it. A path of several relationships is not one element and is not a pattern (4.1).

3.4. Say where each matched element is: the file, the line and column, and the identifier when it has one.

3.5. Give matched elements back as gram that other tools and relate-gram's own commands can read.

3.6. Work in a pipeline: read standard input, several files or a directory of files, and report through the exit status whether anything matched.

3.7. Allow tests that Cypher patterns cannot express, such as ranges and regular expressions, only when asked for, so that a pattern that is not Cypher says so.

3.8. **Be safe with patterns from elsewhere.** A pattern may come from a script, a build configuration or an agent. It can only ever match, and it cannot make a search run without limit (5.7).

## 4. Non-Goals

4.1. Paths longer than one relationship, variable-length or quantified paths, and joins across several patterns.

4.2. `WHERE`, `RETURN`, ordering, aggregation and every other clause. These are Cypher's territory, reached by loading the graph.

4.3. Changing anything. `match` reads.

4.4. A match result as rows of bound variables.

4.5. An index or any other file derived from the graph and kept beside it.

## 5. Proposed Approach (high-level)

### 5.1 Element-sized patterns

A pattern is one node, or one relationship with its two ends.

| Pattern | Matches |
|---|---|
| `()` | every node, and no relationship |
| `()-[]->()` | every relationship with its end nodes; a node with no relationship is absent |
| `()-[:KNOWS]->()` | every `KNOWS` with its end nodes |
| `(:Person {name: "Ada"})-->()` | what goes out from each matching node |
| `(:Person {name: "Ada"})--()` | what is connected to it in either direction |

As in Cypher, a node with no relationship in the asked direction does not match a relationship pattern. The undirected form is accepted in a pattern, though a data file may not contain it.

### 5.2 Cypher's meaning, gram's spelling

Matching follows Cypher. An identifier in a pattern is a variable, so `(ada)` matches every node. Listed labels and properties must be present, and others are allowed. Finding one element by its identifier is therefore a request of its own, outside the pattern (7.1).

The spelling is gram's, narrowed as it is for data. A string is quoted, `city: "London"`, or tagged, as in ``date`2024-01-15` `` or ``md`# Title` ``. A bare word as a value, `city: London`, is an error that suggests the quoted form: gram's wider grammar reads it as a string, and Cypher reads it as a variable. Names, unlike values, may be backquoted. The tags are the ones data may use, which name either a type of value or the language of a string; a tag that names a language does not have to be present in what is searched, since a database does not keep it. These are the data rules of [ADR-025](../adr/ADR-025-gram-profiles.md), and sharing them is what lets a copied element find itself.

### 5.3 Several patterns mean "any of these"

Patterns can be repeated on the command line, pasted as a block or read from a file, as with `grep -e` and `grep -f`. Each is matched on its own, and the results are united, each element once. The unit is the pattern and not the line, since an element written over several lines is one pattern. Written together inside one Cypher `MATCH`, the same paths would instead require all of them.

### 5.4 Answers

The answer to a pattern is a set of elements: every element bound at any position, each once. From that set `match` can give:

- the elements as gram;
- where they are, or their identifiers;
- a count, the names of the files that hold a match, or only the exit status.

A relationship pattern always includes its two ends, so the gram for a whole match is complete: every reference in it is defined there. An answer narrowed to some positions, such as relationships without their ends, would not be.

### 5.5 Opt-in value tests

gram can already write a numeric range (`1800..1900`, or with one end open) and a string with a tag. On request, a range in a pattern can test that a number falls inside it, and a tag of its own, such as `re`, can mark a regular expression. Neither can be confused with data, which may hold no range and no tag outside its list. A line copied from a data file therefore never turns into a test, and a test written without the request is an error.

A regular expression is the one test whose running time depends on how it is written, so it carries limits of its own:

- Constructs that cause catastrophic backtracking are refused when the pattern is read, before anything is searched: repetition nested inside repetition, repeated overlapping alternatives, backreferences and lookaround.
- Matching one expression against one property value takes at most 50 milliseconds. Passing the limit is an error that names the element, never a silent "no match".
- `match` evaluates the expression itself, under these limits, and does not hand it to a database.

### 5.6 With other commands

Because the answer is gram, it can be piped into loading, checking, combining or dividing a graph, or into another `match` to narrow it. Later, a command that changes elements in place, such as giving identifiers to elements that lack them, renaming or deleting, could take the same patterns to say which elements it acts on, leaving the rest as they are.

### 5.7 Patterns as untrusted input

A pattern looks safe to paste after `MATCH` in a Cypher query, and is not: gram and Cypher disagree about where a backquoted name ends. gram lets a backslash escape a backquote inside a name. Cypher reads the backslash as an ordinary character, so the backquote after it closes the name, and what follows is Cypher. This passes relate-gram's check:

```
(`x\`), (m) DETACH DELETE m //`)
```

gram reads one node with an odd identifier. Pasted after `MATCH`, it deleted every node of a test database.

So these hold for every pattern, however matching is carried out (7.7):

- **Parsed whole.** A pattern is read completely as gram, under the forms of 5.1 and, on request, 5.5. Anything left over is an error.
- **No pattern text in a query.** Where a database takes part, the query is written from what was read, never from the pattern's text. Its text is fixed by the shape of the pattern. Values, labels, types and property names are passed as parameters, and variable names are the tool's own.
- **Any name is allowed.** A name that gram can write is matched as that name, so it needs no list of permitted characters.
- **Bounded.** The size of a pattern and the number of patterns have limits.
- **Tested with hostile input.** Tests give the example above, and names holding backquotes, backslashes, quotes and comment markers, in every position.

## 6. Alternatives Considered

- **Options such as `--label` and `--property`.** Set aside: a relationship with conditions on its ends needs an awkward spelling, and the set of options grows without a rule for what they mean together.
- **A selector syntax after CSS or `jq`.** Set aside: a third notation beside the data and the query language.
- **Cypher patterns in Cypher's spelling.** Set aside: an element copied from a file would fail or mean something else (5.2).
- **Identifiers in patterns as literal names.** It makes a copied element a lookup of exactly that element. Set aside: it departs from Cypher's meaning, and a copy is wanted to find the element and others like it.
- **`WHERE`, longer paths, or all of Cypher.** Set aside: they are served by loading the graph and querying it. Following Cypher's meaning keeps room to add some of them later.
- **A recipe for line tools on the one-element-per-line form.** It serves simple searches today and cannot follow a relationship to its ends (section 2).

## 7. Open Questions

7.1. _Decided 2027-01-01._ Lookup by identifier is an option, `--id ada`. It can be repeated, and what it finds is united with what the patterns match (5.3).

7.2. _Resolved by ADR-026 (2.4)._ The default answer is the matched elements as gram; locations, a count, the file names or only the exit status are asked for by option. Still open: context around a match beyond its own ends.

7.3. _Decided 2027-01-01._ Matched elements are rewritten, not copied from the source: each once, however many patterns match it, in identifier order, keeping comments. The default is one element per line, and `--format` chooses the multiline form. Locations still point to the source.

7.4. _Decided 2027-01-01._ An end node is written with its whole definition by default, and on request as a reference with a definition that has no content, `(ada {})`, which, for identified elements, can be combined back into the original without changing it. The option is `--empty-ends` (ADR-026). A node that a node pattern matches is written whole even when empty end nodes are asked for, so the result does not depend on the order of the patterns.

7.5. _Decided 2027-01-01._ One rule for every relate-gram command: 0 is success and the answer yes, 1 means the command ran and the answer is no, and 2 means it could not do what was asked. For `match`: 0 something matched, 1 nothing matched, 2 a bad input file, a usage mistake or trouble reading or writing. `check` keeps 1 for a file with errors, since finding them is its job, and `fix` keeps 1 when errors remain. `load`, `normalize`, `export`, `sum`, `merge` and `part` change from 1 to 2 when they refuse their input, which amends ADR-009, section 2.3, and breaks scripts that test for 1.

7.6. _Decided 2027-01-01._ `match` tolerates graph problems: it searches input that parses and follows the data rules, even with duplicate definitions or undefined references. It prints what matches, reports the problems on standard error and exits with 2 (7.5). Input that does not parse or breaks the data rules is not searched.

7.7. _Decided 2027-01-01._ `match` reads the files directly and uses no database. Its purpose is to work with gram and answer in gram, which is harder through a database; a more complex search is a Cypher query against a loaded graph. Matching is then relate-gram's own code, so agreement with Cypher (3.2) has to be tested.

7.8. _Resolved by ADR-026 (2.3)._ Values compare as Cypher compares them, and a text tag does not change a string. A test compares `match` with Relate.

7.9. Which forms of an element-sized Cypher pattern gram cannot spell, such as a choice of relationship types, and whether any is worth adding to the notation.

7.10. The opt-in: what it is called, which tags mark tests, whether range ends are included, and which regular-expression rules apply within the limits of 5.5.

7.11. Which other commands take patterns first, and what a pattern means to each.

7.12. _Deferred 2027-01-01._ `match` is first a command-line operation, and the Python and TypeScript packages do not offer it. Open for later: whether they will, and how the implementations would stay in agreement, including on the limits of 5.5 and 5.7.

## 8. ADRs

- [ADR-025](../adr/ADR-025-gram-profiles.md): Gram Profiles
- [ADR-026](../adr/ADR-026-match-command.md): The match Command

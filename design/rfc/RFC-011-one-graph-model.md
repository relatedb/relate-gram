---
id: RFC-011
title: One In-Memory Graph Model
status: draft
created: 2027-01-02
adrs: []
---

# RFC-011: One In-Memory Graph Model

## 1. Summary

A program that works with graphs holds more than a database stores. A property graph database keeps nodes and relationships with stored property values. A Cypher query also returns paths, lists, maps and rows. A text file adds comments, repeated mentions and sometimes two definitions of one thing. A tool that reads, combines, searches or forwards graphs needs a place for all of it.

The organizing claim is that one structure can hold these: the **pattern**, a value paired with an ordered sequence of elements, each of which is itself a pattern. The value carries an identifier, labels and properties. A node is a pattern with no elements, and a relationship is a pattern whose two elements are nodes. Interchange is what patterns can hold. Storage is what a particular target accepts, reached by stated rules.

The structure exists already, with its vocabulary, in the `pattern-rs` library, which implements it for Rust, Python and TypeScript. relate-gram, a tool that moves graphs between gram text and the Relate database, holds a graph in a different structure for almost every operation. This RFC states why the pattern should replace them, what adopting it still requires, including for the rows of a query as they pass through a pipeline, and what it leaves open. The work on graphs kept in git (RFC-009) builds on this model.

## 2. Problem / Motivation

**One graph, many structures.** relate-gram holds a graph in these forms, each built for one job:

| Job | What the structure holds | What it lacks |
| --- | --- | --- |
| loading and checking | typed values, relationships pointing at nodes | comments, the written form |
| writing text | statements, values as text, comments | typed values |
| combining and dividing graphs | nodes and relationships keyed by identifier | typed values |
| searching text | every definition of every node and relationship | (joins two of the above) |
| giving identifiers | a flat list with places for new identifiers | typed values |
| exporting a database | the database's rows and values | anything the database lacks |

The Python and TypeScript packages port several of these again.

**The joins between them cost something.** Searching needs typed values to compare and written text to return, so it builds two structures from one file and matches them up by position in the source. The shared gram reader drops a second definition of an identifier, and with it the relationships written on the dropped node. To keep them, the search blanks the identifier out of the text and reads the file again.

**Runtime graphs have nowhere to go.** A path, a list of nodes or a row of a query result is ordinary Cypher output. None of the structures above holds one. Loading rejects the gram that would write one, since a database cannot store it.

**Extra information has one special case.** An annotation attaches data to another part of a graph without changing it. The opt-in support for annotations attaches them to a node or a relationship only, and refuses one on a path or on another annotation. An annotation is stored as a relationship between its target's end nodes, and a path has no such pair.

**The shared model is unused, and its copies differ.** `pattern-rs` defines the pattern and classifies it by its elements: node, annotation, relationship, walk, and "other". relate-gram depends on none of it. `gram-frame`, the library that reads gram for relate-gram, has its own flat table and its own classification, which has already drifted. Version 0.1.11 calls a sequence of relationships a path when each shares a node with the one before, so three relationships leaving one node pass. `pattern-rs` follows the walk and rejects them.

## 3. Goals

3.1. **One model.** One in-memory representation serves reading, checking, writing, combining, dividing, searching, identifying, loading and exporting.

3.2. **Holds what is met.** Any graph that gram text, a Cypher result or a pipeline step produces can be held, whether or not it can be stored.

3.3. **Interchange apart from storage.** What the model holds and what a target keeps are separate statements. A target's limits never narrow the model.

3.4. **Anything can be annotated.** Information can be attached to any pattern, including an annotation, so that the graph can be used much as an entity-component system is.

3.5. **Rows are patterns.** A query result passes through a pipeline one row at a time, each row a pattern.

3.6. **Nothing is lost on the way through.** A tool that reads text and writes it again keeps comments, written order and every definition.

3.7. **The same meaning in every language.** The model is defined independently of files, directories, commands and any one programming language.

3.8. **Existing behaviour is unchanged.** Moving an operation onto the model changes none of its output or diagnostics.

## 4. Non-Goals

4.1. New gram syntax. Gram's bracket form writes patterns with any elements, including walks and annotations of annotations.

4.2. A query language or new graph algorithms.

4.3. Changing Relate's storage or its result types.

4.4. Changing which files `load` and `check` accept today.

4.5. Named graphs and graph membership (RFC-003).

4.6. Choosing whether the languages share one implementation or keep their own.

4.7. Replacing the gram reader. Adopting a data structure does not adopt a parser (5.2).

## 5. Proposed Approach (high-level)

### 5.1 Adopt the pattern and its vocabulary

The model is the pattern of `pattern-rs` (published as `relateby-pattern`):

| Term | Meaning |
| --- | --- |
| **pattern** | a value and an ordered sequence of elements |
| **value**, or **subject** | what a pattern says about itself: identifier, labels, properties |
| **elements** | the patterns a pattern is made of |
| **atomic pattern** | a pattern with no elements |

Other documents in this project say "element" for a node or a relationship of a graph. Here, and in designs built on this model, both are patterns, and "element" means only a pattern inside another.

The classes come from the library too:

| Class | Elements |
| --- | --- |
| node | none |
| annotation | exactly one, of any class |
| relationship | two nodes |
| walk | relationships that form one continuous walk |
| other | anything else |

A relationship's direction is the order of its two nodes.

Several things relate-gram needs are also there to be adopted:

- a **graph of patterns**, which sorts them by class and indexes them by identifier;
- **reconciliation policies** for two patterns with one identifier: keep the first, keep the last, merge labels, properties and elements by stated rules, or refuse;
- graph queries, among them what contains a pattern and what annotates it;
- folds and transformations over patterns and over graphs of them.

### 5.2 The structure, not the reader

`pattern-rs` has its own gram reader. relate-gram reads with `gram-frame`, which gives the positions, repeated keys and strictness that diagnostics need (ADR-007, ADR-016). The two readers also differ on what a chain means. For `(a)-[r1]->(b)-[r2]->(c)`, `gram-frame` gives two relationships, and the `pattern-rs` reader gives one pattern whose first element is the relationship `r1`, which its classification calls "other". The direction is to build patterns from the reader relate-gram has, and to settle the chain's reading between the two projects (7.12).

### 5.3 What the pattern does not yet do

Observed at version 0.7.2, in Rust:

| Need | Today in `pattern-rs` |
| --- | --- |
| anonymous patterns stay distinct | every one has the empty identifier, so its graph unites `(:A) (:B)` into one node with both labels |
| every definition is kept | the graph keeps differing definitions only under the strict policy |
| a node is shared by what refers to it | a pattern owns copies of its elements |
| any runtime value | values have no null and cannot refer to a pattern |
| written order | labels, properties and the graph's contents are unordered |

Text can define one identifier twice, and combining files can meet definitions that differ. The model holds every definition until an operation decides to report, unite or rename them. Anonymous patterns collapsing into one is a loss of data, and adopting the graph of patterns waits on it. The direction is to close these gaps in `pattern-rs` where they are general, and not to fork the structure here.

### 5.4 Kinds where shape is not enough

Shape alone cannot tell several runtime values apart from graph patterns:

| Value | Its shape says |
| --- | --- |
| a walk with no relationships, held as its one node | annotation |
| a walk with one relationship | annotation |
| an empty list | node |
| a list of two nodes | relationship |

A pattern may therefore **declare its kind**, and the declaration wins over the shape. Graph patterns read from gram need none. Paths, lists and rows declare theirs. The library already has the place for this: its classification is replaceable, and its "other" class carries a category chosen by the caller.

A walk also has a start. Two relationships between the same two nodes can be walked from either node, so a Cypher path records where it begins.

### 5.5 Written form travels beside the graph

Comments, source positions, the order of statements and the spelling of values describe a text, not the graph. The direction is to keep them beside the patterns, so that two graphs with equal contents compare equal however they were written. A pattern built in memory has none.

### 5.6 Rows in a pipeline

A row of a query result is a pattern. Columns holding nodes, relationships, paths or other patterns become its elements, in column order. The remaining columns become its properties, named after the columns. For

```
MATCH (a:Person)-[k:KNOWS]->(b:Person)
RETURN a, k, b, k.since AS since
```

a row is a pattern with elements `a`, `k` and `b` and the property `since`.

- A row declares its kind. A row returning two nodes is not a relationship, and a row returning one is not an annotation.
- The same node in many rows is one node referred to many times.
- Two equal rows are two rows.
- A row can be built and passed on before the next one is read. The model does not require the whole result, or a whole graph, to be present.

A later step can annotate a row or any of its elements without altering them, and a step that wants only the graph takes the nodes and relationships the rows refer to.

### 5.7 Profiles and mappings

A **profile** says which patterns and values a target accepts. A **mapping** says how an accepted graph is written there. The strict property graph that a database stores is one profile:

| Pattern | Mapping to a property graph store |
| --- | --- |
| node, relationship | itself |
| annotation on a node or a relationship | a relationship beside its target, as annotations are stored today |
| anything else | either refused, or **reified**: stored as a node whose ordered relationships point to its elements |

Reification can hold any pattern, and it adds nodes and relationships that queries see. A store therefore uses it only when asked, and keeps reified patterns apart from data.

Gram files follow the same shape. The data profile accepts what can be stored. A wider profile would accept every pattern, and would need a file kind of its own (7.6).

### 5.8 Operations over the model

Text is read into patterns and written from them. Combining, dividing, searching, identifying, loading and exporting are then defined on patterns, and files and commands sit at the edges. This gives the language packages something to share other than directory layouts and command lines.

The draft model for Relate result graphs (RFC-006) is the strict property graph. It becomes a profile of this model.

## 6. Alternatives Considered

6.1. **Keep the specialized structures and convert between them.** Rejected: each conversion loses something (typed values one way, comments the other), and each new operation picks a structure that almost fits or adds one.

6.2. **Use the strict property graph as the model.** Rejected: it cannot hold a path, a list, a row, a second definition, or an annotation of anything but a node or a relationship.

6.3. **Define a pattern structure of relate-gram's own.** Rejected: it would be a third definition of the same structure, and the second has already drifted from the first on what a walk is.

6.4. **Use the reader's flat table as the model.** Rejected: it keeps one definition of an identifier and drops the rest, and it has no declared kinds. It remains the way into the model (5.2).

6.5. **Use an in-memory Relate database as the model.** Rejected: results have to be mapped back to source positions, and input that does not load cannot be held.

6.6. **Give each runtime value its own type.** Rejected: nodes, paths, lists and rows would each need their own traversal, annotation and text form.

6.7. **Decide every class by shape, with no declared kinds.** Rejected: the four values of the table in 5.4 would be read as something else.

## 7. Open Questions

7.1. Which kinds exist, and how is a declared kind written in gram: a reserved label, a reserved property, or something beside the pattern?

7.2. What does a row do with a column name when the column is an element? Elements are ordered but unnamed, and a pipeline step may want `b` by name.

7.3. What does a null or missing element column become? Leaving it out shifts the elements after it.

7.4. May a property value refer to a pattern, as a Cypher map holding a node does? If not, how is such a column held?

7.5. How is a path's start recorded, and can it be derived where the walk is unambiguous?

7.6. Is there a gram file kind for the whole model, and what is it called? Which commands accept it?

7.7. How are patterns built from the reader's table, and does the reader then drop its own classification or take the library's?

7.8. Which identifiers must survive a pipeline? Annotating a pattern from elsewhere needs one.

7.9. Where are reified patterns kept in a database before named graphs exist?

7.10. What does holding every definition and the written form cost at about 100,000 patterns, and can a tool that needs neither avoid paying for them?

7.11. Does an annotation belong to its target when graphs are combined or divided, so that it follows the target into a part?

7.12. Is a chain several relationships or one nested pattern?

7.13. How does an anonymous pattern keep its own identity: an optional identifier, or one assigned for the life of the graph in memory?

7.14. Are elements copies, or references resolved through the graph? Copies keep a pattern usable on its own, as a pipeline needs; references keep one definition of each node.

7.15. Do the Python and TypeScript forms of the library behave as the Rust one does on the points in 5.3?

## 8. ADRs

_(populated automatically as `/adr-create` links ADRs to this RFC)_

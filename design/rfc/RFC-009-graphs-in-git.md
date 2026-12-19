---
id: RFC-009
title: Graphs in Git
status: draft
created: 2026-12-19
adrs: []
---

# RFC-009: Graphs in Git

## 1. Summary

A property graph kept as text files in a git repository can be read, searched, edited and reviewed with the same tools as code. It is only useful if git can also combine work done on separate branches. Plain git merges lines, not graphs. When two branches stay apart for a long time, as they routinely do when agents do the work, text forms of a graph either report conflicts between edits that are independent, or merge cleanly into a graph that is wrong: a relationship to a node the other branch deleted, or two definitions of one element.

The organizing claim is that the files can stay the source of truth, edited directly by people and ordinary tools, and still merge well. Merging inside a database is not required to get there. What makes a text form merge well or badly is a small number of choices: how the data is laid out in files and lines, how elements are identified, what does the merging, who writes the files, and how a dataset is divided into graphs that are written separately.

This RFC defines the problem, the goals and a rubric for judging any approach. Relate is an embedded Cypher graph database, and gram is a text notation for graphs that this project loads into Relate and exports from it. The question is whether, and how, gram can be the merge-friendly text form for Relate graphs. Candidate directions are left open until the spikes that measure them have run.

## 2. Problem / Motivation

Relate can keep its data in four forms:
- **Parquet**, its default, is binary.
- **A JSON snapshot** is text, but one large document that is rewritten whole.
- **A bundle** is a single zip file.
- **A markdown vault** keeps one file per node, with YAML frontmatter for properties and relationships written as links in the source node's file. It is the best of the four for git.

The markdown vault still has problems on long-lived branches:
- **Derived files rewritten on every write.** An index and a log are regenerated from the whole graph each time the database writes, so any two branches that wrote both changed them.
- **Engine state beside the data.** A hidden folder holds the manifest, id counters, the write-ahead log and the vector embeddings.
- **Relationships in one end's file.** Two branches that each add a relationship from the same node edit neighboring lines of one list.
- **Identity is the file path.** A rename rewrites every file that refers to the node, and a reference to the old name added on another branch merges cleanly and points nowhere.
- **Dangling links become nodes.** A link to a node another branch deleted brings that node back as an empty one, without warning.

gram, as this project exports it today, has two hazards of its own:
- **New elements pile up at the end.** Export writes elements in the order they were created, so two branches that each add elements append at the same place in the file and conflict.
- **Generated identifiers collide.** Elements without an identifier receive sequential ones at export, so two branches that each create one write the same identifier for different elements.

**Agents make this pressing.** As of late 2026, hundreds of agents working on one codebase at once are documented, and teams of about a thousand have been reported. Every agent works on its own branch, so divergence is the normal case. Two projects built for agent use kept their shared data as text in git and later moved the source of truth into a database:
- **Beads**, an issue tracker for coding agents, after merge conflicts and data loss.
- **Logseq**, an outliner, to get real-time sync.

Both gave up hand editing, and Logseq then had to add a read-only text mirror to win back search and version control. The reasons each gave were defects of its own format: a file every writer touches, sequential or title-based identity, two sources of truth kept in sync, structure carried by indentation.

Several databases offer branching and merging inside the database, per row or per cell. Their stored form is private to the database and cannot be edited by hand, which gives up the reason for keeping text.

## 3. Goals

These starting points are fixed:
- **The files are the source of truth.** Relate is a tool for querying them.
- **Only nodes and relationships are versioned.** Schemas, constraints and indexes will later be graphs too.
- **The target size is about 100,000 elements.**
- **Plain git is strongly preferred.** Specialized tooling is welcome only as an optional upgrade.

The goals:

3.1. **Editable with ordinary tools (G1).** One element is readable and editable without special software. Searching finds whole elements, line edits change what they appear to change, and the first or last lines of a file are valid on their own.

3.2. **Composable (G2).** Joining valid files gives a valid file whose graph is the union of theirs.

3.3. **Divisible (G3).** Splitting a valid file at element boundaries gives valid files. References across the pieces resolve when they are loaded together, and are reported when they are not.

3.4. **Mergeable (G4).**
- Independent edits merge without conflict.
- A merge without conflict never yields an invalid or wrong graph.
- Real conflicts are small and say which element and property are in conflict.

3.5. **Small, local diffs (G5).** A change to one property is a one-line change, and nothing else in the files moves.

3.6. **A stable canonical form (G6).** Writing an unchanged graph gives the same bytes, and a small change to the graph gives a small change to the text.

3.7. **Parallel agents (G7).** Many agents can each take a part, work apart and return changes that combine cheaply. The cost of combining grows with the size of the changes, not with the number of agents or the size of the graph.

3.8. **Queryable from the files (G8).** Relate answers queries over the files without a separate import step someone has to remember to run.

3.9. **Full fidelity (G9).** Everything Relate stores on nodes and relationships survives the round trip.

3.10. **Plain git first (G10).** Every goal above is judged first with plain git and standard tools. Tooling can improve a result, but must not be needed to reach an acceptable one.

**The rubric.** Approaches are scored on thirteen criteria, each from 0 to 3:

| Score | Meaning |
| --- | --- |
| 3 | meets the goal with plain git |
| 2 | needs optional tooling or a convention |
| 1 | meets it in part |
| 0 | does not meet it, or meets it only by giving up hand editing |

| # | Criterion |
| --- | --- |
| R1 | false conflicts |
| R2 | silent damage |
| R3 | conflict legibility |
| R4 | line tools |
| R5 | composition |
| R6 | division |
| R7 | diff locality |
| R8 | canonical stability |
| R9 | concurrent identity |
| R10 | parallel agents |
| R11 | query from files |
| R12 | fidelity |
| R13 | size in git |

A suite of merge scenarios makes the criteria measurable. It is written as graph operations on two branches with an expected outcome, so every candidate runs the same cases. Parallel agents are measured with 32 agents (today), 1,000 (the frontier) and 10,000 (a stress test).

## 4. Non-Goals

4.1. Versioning schemas, constraints, indexes or ontologies. They will become graphs later, and nothing here should prevent that.

4.2. Graphs much larger than 100,000 elements. Larger graphs should degrade gracefully, but not at the target size's expense.

4.3. Replacing Relate's storage engine, its write-ahead log or its default binary form.

4.4. Real-time collaboration without conflicts. Merges happen at branch boundaries.

4.5. Storing derived values as versioned data. Vectors computed from an element's own text by a model are treated as part of an index where possible. Inline vectors remain supported, with their costs stated.

## 5. Proposed Approach (high-level)

Candidate directions are not chosen yet. They will be filled in from spikes that score each candidate with the rubric and the scenario suite. The problem has five independent axes, and a direction makes a choice on each.

### 5.1 Layout

How a graph is written into files and lines. The candidates range over:
- one file or many;
- one element per line, one statement per line, or one element per file;
- the order elements appear in, which decides whether independent additions land next to each other;
- what is kept out of the edited files because it can be derived.

### 5.2 Identity

How an element is named so both branches mean the same element. The candidates:
- written identifiers;
- key properties;
- content hashes;
- random identifiers;
- identifiers scoped to a writer.

Each has its own behavior for concurrent creation and for renames.

### 5.3 Merge

What combines two branches:
- plain git's line merge;
- git's union merge with a validity check afterwards;
- a merge driver that understands graphs, as an optional upgrade;
- composition that avoids merging altogether.

### 5.4 Workflow

Who writes the files (people, tools, or the database exporting after a write), and how Relate reads them: whole each time, cached, or incrementally.

### 5.5 Composition

How a dataset is divided into separate graphs that are written apart and joined by bridges: graphs of relationships between elements of other graphs. Each graph keeps its own definitions, and nothing is combined property by property.

### 5.6 Cross-cutting

These apply whichever direction is chosen:
- a check after every merge that finds what a text merge cannot see, such as dangling endpoints, duplicate definitions and deletions that came back;
- a normalizing step that restores the canonical form after hand edits.

## 6. Alternatives Considered

6.1. **Branching and merging inside the database.** Rejected: the stored form becomes private to the database and cannot be edited by hand. Systems of this kind remain benchmarks for merge quality.

6.2. **Conflict-free replicated data types as the stored form.** Rejected for storage: their documents and operation logs cannot be edited by hand. Their merge rules remain candidates for an optional merge tool.

6.3. **Relate's markdown vault as is.** Kept as the baseline every candidate is measured against.

## 7. Open Questions

7.1. What counts as the same element across branches. Deliberately open: the spikes compare identity schemes rather than assuming one.

7.2. Whether a relationship is stored with one endpoint, with both, or by itself.

7.3. Whether long text belongs in the same file as the structure or beside it.

7.4. Whether the canonical form is enforced by a check or a hook, or only produced by export.

7.5. How opaque values such as vectors are kept from spoiling the files for everything else.

7.6. Whether one element per line can coexist with merging by property. Plain git merges whole lines, so either an element is one line and two edits to it conflict, or it spans lines and line tools stop returning whole elements.

7.7. Whether the rule that an element is defined only once can stay as it is. Under union merging, two edits to one element become two definitions, and only the merge base can tell which properties each side changed.

7.8. What a bridge between graphs may contain, who owns it, and how it stays valid while the graphs it joins change.

7.9. How a query sees several graphs: one at a time, as a union, or by following bridges.

7.10. Whether annotations stay in the graph of the element they annotate, or become a graph of their own joined by a bridge.

## 8. ADRs

_(populated automatically as `/adr-create` links ADRs to this RFC)_

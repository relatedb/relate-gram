---
id: RFC-009
title: Graphs in Git
status: accepted
created: 2026-12-19
adrs: [ADR-020, ADR-021, ADR-022, ADR-023, ADR-024, ADR-025]
---

# RFC-009: Graphs in Git

> Builds on [RFC-011](RFC-011-one-graph-model.md): the graph that the files hold, and that `sum`, `merge`, `partition` and the check work on, is a profile of RFC-011's in-memory model.
>
> Amended 2026-12-29 (sections 3.2, 3.3, 5.1, 5.5, 5.8, 6.12, 7): combining and dividing graphs are stated as three operations, `sum`, `merge` and `partition`.
>
> Amended 2026-12-29 (sections 3.2, 7.19 to 7.22): `merge` combines differing definitions of one element instead of reporting them, and ADR-024 answers the open questions on the three operations.
>
> Amended 2026-12-29 (sections 3.3, 3.6, the R8 criterion, the introduction of 5, 5.4, 5.7, 5.8 and 7.4): wording only. "Canonical" gives way to the format names of ADR-021's amendment.

## 1. Summary

A property graph kept as text files in a git repository can be read, searched, edited and reviewed with the same tools as code. It is only useful if git can also combine work done on separate branches. Plain git merges lines, not graphs. When two branches stay apart for a long time, as they routinely do when agents do the work, text forms of a graph fail in one of two ways:
- they report conflicts between edits that are independent;
- or they merge cleanly into a graph that is wrong: a relationship to a node the other branch deleted, or two definitions of one element.

The organizing claim is that the files can stay the source of truth, edited directly by people and ordinary tools, and still merge well, without merging inside a database. What makes a text form merge well or badly is a small number of choices:
- how the data is laid out in files and lines;
- how elements are identified;
- what does the merging;
- who writes the files;
- how a dataset is divided into graphs that are written separately.

Relate is an embedded Cypher graph database, and gram is a text notation for graphs that relate-gram, the tool this RFC belongs to, loads into Relate and exports from it. Ten time-boxed experiments (spikes) measured candidate forms against a fixed suite of merge scenarios, with up to 10,000 simulated agents merging into a graph of 100,000 elements. They point to one direction:
- **Files.** gram files named by a prefix of each element's identifier, with one property per line; the number of files is a setting. Line tools see whole elements only in a single stream file derived from the committed files, so the goal of editing with ordinary tools is met only in part.
- **Identifiers.** Minted so that concurrent writers cannot collide.
- **A check after every merge**, catching what a text merge cannot see.
- **Querying in place.** Relate reads the files directly.

Where data has one natural writer, a dataset can also be divided into separately owned graphs that change each other only through proposals. This RFC states the problem, the goals, that direction and what it leaves open.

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

gram, as relate-gram exports it today, has two hazards of its own:
- **New elements pile up at the end.** Export writes elements in the order they were created, so two branches that each add elements append at the same place in the file and conflict.
- **Generated identifiers collide.** Elements without an identifier receive sequential ones at export, so two branches that each create one write the same identifier for different elements.

Measured on 16 pairs of independent edits that should merge without conflict, under plain git:
- the vault as committed merged none cleanly;
- the vault without its hidden folder merged 3;
- the vault without its hidden folder or its two derived files merged 11, by a convention Relate does not support today;
- gram as exported merged 3.

In both forms, a node deleted on one branch came back when the other branch added a relationship to it.

**Agents make this pressing.** As of late 2026, hundreds of agents working on one codebase at once are documented, and teams of about a thousand have been reported. Every agent works on its own branch, so divergence is the normal case. Two projects built for agent use kept their shared data as text in git and later moved the source of truth into a database:
- **Beads**, an issue tracker for coding agents, after merge conflicts and data loss.
- **Logseq**, an outliner, to get real-time sync.

Both gave up hand editing, and Logseq then had to add a read-only text mirror to win back search and version control. The reasons each gave were defects of its own format: a file every writer touches, sequential or title-based identity, two sources of truth kept in sync, structure carried by indentation. Sources are in the survey reports beside the design note (`design/notes/2026-12-19-relate-gitops-survey/`).

Several databases offer branching and merging inside the database, per row or per cell. Their stored form is private to the database and cannot be edited by hand, which gives up the reason for keeping text.

## 3. Goals

These starting points are fixed:
- **The files are the source of truth.** Relate is a tool for querying them.
- **Only nodes and relationships are versioned.** Schemas, constraints and indexes will later be graphs too.
- **The target size is about 100,000 elements.**
- **Plain git is strongly preferred.** Specialized tooling is welcome only as an optional upgrade.

The goals:

3.1. **Editable with ordinary tools (G1).** One element is readable and editable without special software. Searching finds whole elements, line edits change what they appear to change, and the first or last lines of a file are valid on their own.

3.2. **Composable (G2).** Graphs combine by an operation whose treatment of identifiers is stated, not left to whether they happen to collide. There are two:

| Operation | Inputs | The same identifier in two inputs means | `A` with a copy of `A` gives |
| --- | --- | --- | --- |
| `sum` | closed graphs: every reference resolves inside its own input | two different elements | two copies of every element |
| `merge` | graphs or parts of one identifier space | the same element | `A` |

- **`sum` keeps every element of every input distinct.** Identifiers are local to their input. An identifier changes only when it collides or depends on one that does: a relationship identifier that embeds its start node's (5.2) changes when that node is renamed. References within the input change with it. A reference never resolves in another input. Which input an element came from need not be recoverable.
- **`merge` joins by identity.** The definitions of one element combine: labels are united, and a later input's property values and relationship type replace earlier ones. Anonymous elements stay distinct. Only a structural clash is a conflict: a node and a relationship with one identifier, or one relationship with different end nodes. It takes no merge base, unlike the line merge of G4.
- **Plain tools cover the case without collisions.** Files whose identifiers are already disjoint can be joined with `cat`; renaming on collision needs a tool.
- **Why both.** Graphs extracted from unstructured sources repeat identifiers that may or may not mean the same thing: an `akollegger` found in writing about Neo4j need not be the `akollegger` found in writing about Austrian academia. `sum` keeps both, and resolving entities is a later step with rules of its own domain.
- **The strict check is neither operation.** `check --join` (ADR-020) holds a set of files to the one-definition rule, so it reports a duplicate definition even when the two are identical, which `merge` would combine and `sum` would rename.
- Graph membership, and bridges that relate elements of separate graphs, belong to named graphs, which are later work.

3.3. **Divisible (G3).** `partition` (`part` for short) divides a graph into parts at element boundaries. Each part can be read, edited and checked on its own.
- Every element is defined in exactly one part. A part may refer by identifier to elements defined in other parts, so a part is in general a partial graph. Loaded alone, such references are reported; how they are treated otherwise is left to an ADR.
- **`merge` of all the parts gives back the original graph**, however it was divided: `merge(part(A)) = A`, with equal text in the multiline format, comments and the header record aside.
- `sum(part(A)) = A` holds only when no reference crosses between parts, since `sum` never connects one input to another.

3.4. **Mergeable (G4).**
- Independent edits merge without conflict.
- A merge without conflict never yields an invalid or wrong graph.
- Real conflicts are small and say which element and property are in conflict.

3.5. **Small, local diffs (G5).** A change to one property is a one-line change, and nothing else in the files moves.

3.6. **A stable written form (G6).** Writing an unchanged graph gives the same bytes, and a small change to the graph gives a small change to the text.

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
| R5 | composition as a disjoint union (G2) |
| R6 | division |
| R7 | diff locality |
| R8 | form stability |
| R9 | concurrent identity |
| R10 | parallel agents |
| R11 | query from files |
| R12 | fidelity |
| R13 | size in git |

R1 to R12 measure the goals above. R13 measures a cost: what the repository grows by as the graph changes.

A suite of merge scenarios makes the criteria measurable. It is written as graph operations on two branches with an expected outcome, so every candidate runs the same cases. Parallel agents are measured with 32 agents (today), 1,000 (the frontier) and 10,000 (a stress test).

## 4. Non-Goals

4.1. Versioning schemas, constraints, indexes or ontologies. They will become graphs later, and nothing here should prevent that.

4.2. Graphs much larger than 100,000 elements. Larger graphs should degrade gracefully, but not at the target size's expense.

4.3. Replacing Relate's storage engine, its write-ahead log or its default binary form.

4.4. Real-time collaboration without conflicts. Merges happen at branch boundaries.

4.5. Storing derived values as versioned data. Vectors computed from an element's own text by a model are treated as part of an index where possible. Inline vectors remain supported, with their costs stated.

4.6. Named graphs, graph membership and bridges between graphs. Named graphs and membership are the subject of RFC-003; bridges are later work.

4.7. Enforcing ownership of, or access to, graphs. Owned graphs (5.5) are a convention, checked after the fact.

4.8. Changing how hosting services merge.

## 5. Proposed Approach (high-level)

The problem has five independent axes, and a direction makes a choice on each (5.1 to 5.5). Opaque values such as vectors cut across all five (5.6). The direction below is the one the measurements support. The full scores and the evidence are in section 5 of the design note `design/notes/2026-12-19-relate-gitops.md`; the spikes hold the data.

**Storage and interchange.** relate-gram's loading and export rules were written for interchange: a file is a complete graph that stands on its own, like a JSON file, and can be read with or without a database. Its identifiers only have to wire that one file together and may be throwaway (`n0`, `r0`), anonymous elements are allowed, and a reference with no definition in the file is a warning. Files kept in git as the source of truth are storage, and need more: when one graph is split over several files, every element has a durable identifier that cannot collide across them, the files together are the whole graph so every reference resolves, and the text is in one fixed form. It is the same gram read under a stricter profile, not a second format. The strict check (ADR-020) is the test that a set of files meets that profile, and most of the decisions below (5.2, 5.4) replace an interchange default with a storage one. Identity taken from a property (ADR-001) belongs to interchange as it stands: in storage the written identifier is the identity, and 7.18 asks how the two meet.

The direction applies to graphs in one identifier space, which is what Relate queries today. Graph membership, identity as a pair of graph and identifier, and reloading files that changed are the subject of RFC-003 (named graphs). Prefixed identifiers (G2) are the form that works before named graphs exist. Whether they remain one afterwards is RFC-003's open question 7.1, which asks how an element records its graph: as a property, a label, a relationship to the graph's meta node, or as part of its identifier.

### 5.1 Layout: files by identifier prefix, one property per line

**The direction.**
- **Many files.** A graph is written as many gram files, each holding the elements whose identifiers share a prefix. A relationship goes with its source node, so it sorts beside it.
- **One property per line.** Inside a file, elements are sorted by identifier, and each property is on its own line, with keys sorted.
- **A setting for the number of files.** It runs from a few hundred files to one per element, the limit.

**Why the format and not the count.** The format, not the number of files, decides the false conflicts:
- With one property per line, 10,000 simulated agents doing scattered work left 47 false conflict regions, against about 1,000 with one element per line.
- 256 and 4,096 files gave the same result.
- The false conflicts left are whole elements added or removed next to each other. Only one file per element removes them.

**Why the count matters anyway.** The number of files decides the costs:
- Up to a few thousand files open for a query as fast as one, in 1.2 to 1.3 s at 100,000 elements. Packed, they take a quarter of the space of one file per element or less: 3.4 MB against 14.3 MB at 4,096 files, after a short history.
- 100,000 files took 2.75 s to open, committed three times slower, and need rules for file names that are not safe on every file system.

**The layout's partitions are storage.** A partition file is a shard of one graph, one particular `partition` (G3), cut by identifier for storage. Its boundary follows the identifier prefix and carries no meaning for the data: the elements in it are not a coherent subgraph, and nothing should load, edit or own a single one as if it were a graph. Other ways of partitioning may give parts that are meaningful units of work. Parts of a graph are handed out by another route (5.5): a query or neighbourhood for an agent's task, or a graph of its own for data with one owner. A partition chosen for its meaning, at element boundaries a person or a query chose, is a different thing from sharding. Where named graphs exist, files are laid out by graph first and by partition within the graph, so a partition never spans graphs; this is the form that fits whichever way RFC-003's question 7.1 is answered.

**Line tools.** One element per line is the form in which `grep`, `head` and `split` see whole elements. Because every layout is gram that `cat` joins, that form is derived from the files: a single stream file, sorted by identifier, for line tools, exchange, pipes and agents writing in bulk. It is not the committed form. G1 is therefore a partial miss. On the committed files, `grep` finds property lines rather than whole elements, and the stream file that meets G1 in full is made by a tool, while G10 asks that an acceptable result need none (7.12). One committed file failed at scale: every merge rewrote 6 MB, and listing one element's history took 16 s.

### 5.2 Identity: minted where tools create, readable where people write

- Every element created concurrently needs an identifier that no other writer can mint, relationships included. An anonymous relationship can be silently doubled by a merge, and sequential identifiers, which relate-gram's export writes today for elements without one (ADR-002), collided on every concurrent creation.
- Where tools and agents create, identifiers are minted under the writer's own prefix. A writer delegates sub-prefixes to its sub-agents (`p1_2` under `p1`), so nested teams never collide. The prefix records who minted an element. It does not decide which file the element is written to, which the layout of 5.1 decides, and it does not give the writer a region of the graph to work in.
- Where people write, readable identifiers stay, with the check below reporting any collision.
- Anonymous elements remain valid gram, and relate-gram generates no identifier for them when it loads. Files meant for concurrent writing or composition give every element an identifier, and a check can report the ones that have none.
- Names belong in properties. An identifier derived from data treats equal data as one element, and renaming through the identifier breaks references made on another branch. When a rename is unavoidable, an alias from the old identifier to the new one keeps references working. gram has no syntax for an alias; the spikes wrote it as an element with a reserved label, and its form is left to an ADR.

### 5.3 Merge: plain git and a check as the floor, a merge driver as the upgrade

- **Plain git.** Plain git's line merge is the floor, because it is what every host and every tool runs.
- **A strict check after every merge.** It makes a node referenced but never defined an error, which catches the clean merges that produce a wrong graph: a deleted node's new relationship, a reference to a renamed node's old name. It removed all such damage in the scenario suite but one case: a relationship's type changed on one branch while the other branch set a property on it.
- **The rule that an element is defined in one place stays.** relate-gram loads an element from one definition and treats every other mention as a reference (ADR-001, ADR-004). Merging property by property needs the merge base. Relaxing the one-definition rule would not give it, and would hide duplicate definitions.
- **A merge driver, as an optional upgrade.** A merge driver is a program git calls to merge files of one type. A gram-aware driver with the merge base merges element by element and property by property, and names the conflicting field. It merged every independent edit in every layout. It must recognize renames only by identical content, never by similarity, which moved an edit onto the wrong element. Hosting services and some git front ends do not run custom drivers, so it improves merges made in a clone and is never relied on. A bare repository merging with `git merge-tree` does not run it either.

### 5.4 Workflow: tools keep the files in one form, and Relate reads them in place

- Whatever writes the files (export, a database checkpoint, a formatter) writes the multiline format. A check reports drift, so that a hand edit's reformatting does not spread into unrelated diffs.
- Relate opens the files through a plug-in that reads them when the database opens and writes changes back. There is no import step. Queries then run as fast as from Relate's own store.
- Nothing derived from the data lives in the edited files: no index, counters, digests or generated views.
- Swarms, many agents working on parallel branches, need a repository that integrates their branches cheaply and is maintained, since git's default background maintenance corrupted five of six repositories that committed every 100 ms.

### 5.5 Composition: owned graphs beside the shared graph

**How an agent takes a part of one shared graph.** An agent works on a topic, a neighbourhood or the result of a query, and the elements it edits are spread over every partition. Scattered edits are therefore the case to plan for, and the measurements of them (SPIKE-018) are the ones that matter: one property per line removes most false conflicts, and a merge driver the rest. Handing each agent a contiguous slice of identifiers, as some simulated swarm runs did, models work that real tasks do not look like.

- **For data with one natural writer** (generated, imported, or delegated to one agent), the dataset is divided into graphs, each written by one owner. A writer changes another owner's graph only by proposing the change, with the old value, in a log it owns. The owner applies the proposal if the old value still holds, and reports a conflict otherwise.
- **Composing owned graphs.** Each owned graph is closed: it refers only to its own elements, and its identifiers carry the graph's prefix. Their `sum` (G2) therefore renames nothing: it is a disjoint union that Relate loads as one graph, and the prefixes show which graph each element came from.
- **Relationships between owned graphs** belong to bridges. In the spikes, a bridge was a file of relationships whose endpoints, named with the prefixed identifiers, lie in the graphs it joins. Such a file is not valid alone, so combining it with those graphs is a `merge`, not a `sum`. Bridges as a model of their own (what they contain, how membership in a graph is recorded, and how a query reads across them) wait for named graphs, which are later work.
- **Results.** In the scenario suite this gave no git conflict and no silent damage. It needed no database support: it is a convention over files plus a tool that applies proposals.
- **Costs.** Its costs are steps (a proposal, a merge and the owner's commit per change to a neighbour) and an owner who is present. Where many writers edit the same elements, one shared graph under the layout of 5.1 fits better.
- **Annotations**, which relate-gram loads through an opt-in extension (RFC-008, ADR-019), fit as a graph of their own.

### 5.6 Opaque values: a declared index, not stored vectors

- **Embeddings computed from an element's own text** are declared, not stored. Today relate-gram writes vectors inline with the `embedding` tag (ADR-014, RFC-002), and Relate has no way to declare such an index, so this is a request to Relate. A declaration names the source property and the model, and vectors are computed and cached outside the files. This was the only form with no false conflict and no stale vector, and it keeps the repository at the size of the text.
- **Vectors that are the only copy of their information** stay in the files, last in the element and on lines of their own, with the model and a hash of the source text recorded beside them, so that a check can report stale vectors.

### 5.7 How the direction scores

| Criterion | One stream file | Prefix files, one property per line (5.1) | One file per element (5.1's limit) | Owned graphs (5.5), one file per graph, one element per line |
| --- | --- | --- | --- | --- |
| R1 False conflicts | 1 | 2 | 3 | 2 |
| R2 Silent damage, with the check | 2 | 2 | 2 | 2 |
| R3 Conflict legibility | 2 | 2 | 3 | 2 |
| R4 Line tools on the committed files | 3 | 1 | 2 | 3 |
| R6 Division | 3 | 2 | 2 | 3 |
| R9 Concurrent identity, minted identifiers | 1 | 2 | 2 | 2 |
| R10 Parallel agents | 1 | 2 | 3 | 2 (estimated) |
| R11 Query from files | 2 | 2 | 1 | 2 (estimated) |
| R13 Size in git | 1 | 3 | 2 | 3 (estimated) |

The R10 score for prefix files includes runs where each agent edited a contiguous slice of identifiers, which is how a planner would hand out partitions. With scattered edits, the likely case (5.5), partition files with one element per line did no better than one file (SPIKE-018). One property per line kept false conflicts low (47 regions at 10,000 agents), and the merge driver removed the rest in the runs up to 1,000 agents. The score therefore holds only if it does not depend on work being handed out by partition.

The other criteria tie across these forms. Composition scores 3 when identifiers carry their graph's prefix, since joining the files is then a disjoint union; diff locality and fidelity score 3; form stability scores 2, since it holds only while the files stay in that form.

### 5.8 Decisions left to ADRs

The direction leaves these choices to ADRs, with the evidence above as their starting point:
- identifier scheme and partition assignment, together with the layout, after the spike of 7.17;
- the layout: the default number of files and the rule that derives file names from identifiers (7.11), and where a relationship is written, with its source node as measured or elsewhere (7.2);
- the multiline format: key order, line breaks and the place of long values, and the derived stream file and how it is made;
- identity: how identifiers are minted under a writer's prefix and delegated to sub-agents, replacing the sequential identifiers of ADR-002, and the form of an alias;
- composition and division: how `sum`, `merge` and `partition` behave (G2, G3), and how a part that refers to elements in other parts is treated when it is loaded or checked alone, and how the join check relates to each operation;
- the strict check: which findings are errors after a merge, and where it runs, such as a gate in continuous integration;
- the merge driver: whether to build it (7.15), and its rules for renames;
- owned graphs: the form of a proposal log and how an owner applies it;
- the declared embedding index: what it names and where its vectors are cached, beside ADR-014;
- swarm merging and repository upkeep: the measurements favour a balanced tree of merges over one after another, regular packing, maintenance in the foreground and integrity checks;
- working-tree hygiene: Relate's hidden folder and lock files kept out of git, and the transient errors seen after commits at 100,000 files.

## 6. Alternatives Considered

6.1. **Branching and merging inside the database.** Rejected: the stored form becomes private to the database and cannot be edited by hand. Systems of this kind remain benchmarks for merge quality.

6.2. **Conflict-free replicated data types as the stored form.** Rejected for storage: their documents and operation logs cannot be edited by hand. Their merge rules remain candidates for the optional merge driver.

6.3. **Relate's markdown vault as is.** Kept as the baseline. It merged none of 16 independent edits cleanly as committed, and 11 once its derived files and engine state were left out of git. It still brought deleted nodes back as empty nodes.

6.4. **One gram file, one element per line, as the committed form.** Rejected: it conflicted on any two edits to neighbouring lines (5 of 16 independent edits merged), wrote 6 MB per merge at 100,000 elements, and took 16 s to list one element's history. It stays as the derived stream form.

6.5. **Partition files with one element per line.** Rejected as the committed form: one element per line kept twenty times the false conflicts of one property per line at swarm scale, at any number of files.

6.6. **One file per element as the only layout.** Subsumed as the limit of 5.1's setting. As the default, it costs twice the opening time, three times the commit time and about four times the packed size, for the last few false conflicts.

6.7. **git's union merge with a validity check and tombstones (markers left in place of deleted elements).** Rejected:
- it needs tombstones, or deleted elements come back;
- it can splice elements written over several lines, and when two changes fall close together it keeps the unchanged lines between them twice, which silently doubled an anonymous relationship;
- it always commits, so the check alone stops a bad merge;
- hosted merges ignore it;
- the layout of 5.1 merged better without it.

6.8. **Identifiers derived from the data**, such as a key from a name. Rejected: equal data merges into one element, and renames break references made elsewhere.

6.9. **Vectors stored as ordinary data by default.** Rejected: vectors were over 90% of the bytes, and every re-embedding conflicted with every other change and added the whole set to the history again.

6.10. **A merge driver as a requirement.** Rejected: hosting services do not run it, so the plain-git result has to be acceptable on its own.

6.11. **Relate's markdown vault without its derived files and engine state.** Set aside. It already keeps one file per node with one property per line, and merged 11 of 16 independent edits. Its remaining failures come from its own form:
- relationships are listed in the source node's file, so two branches adding relationships from one node conflict;
- identity is the file name, so changing a name is a rename that rewrites every reference;
- a link to a deleted node brings it back as an empty node, and two branches creating one identifier with different names give two nodes without a conflict.

Its layout lesson, one property per line, is kept in 5.1.

6.12. **A `sum` that resolves a reference in another input** when its own input does not define it. It would make `sum(part(A)) = A` hold for every partition. Rejected: an unrelated input that happens to define the identifier would be connected to the reference without a word. `merge` is the operation that connects by identity.

## 7. Open Questions

Questions 7.1 to 7.10 were posed before the spikes and keep their numbers. An answered question says so, with the answer.

7.1. What counts as the same element across branches. *Answered:* an identifier minted without coordination, under the writer's prefix, or a written identifier where people write; not a key derived from data (5.2).

7.2. Whether a relationship is stored with one endpoint, with both, or by itself. *Mostly answered:* with its source node's prefix, so it sorts beside its source; by itself at the one-file-per-element limit. Storing it with both ends was not measured.

7.3. Whether long text belongs in the same file as the structure or beside it. *Answered:* in the same file, in its property; gram has no way to refer from an element to a file (ADR-021, 3.5).

7.4. Whether the written form is enforced by a check or a hook, or only produced by export. *Answered:* produced by every writer and reported by a check; a hook is a team's choice (5.4).

7.5. How opaque values such as vectors are kept from spoiling the files for everything else. *Answered:* a declared index for derived embeddings; other vectors last, on their own lines, with their provenance (5.6).

7.6. Whether one element per line can coexist with merging by property. *Answered:* not in the committed files under plain git. One property per line merges by property, and the one-element-per-line stream is derived from the files for line tools (5.1). A merge driver merges by property in any layout.

7.7. Whether the rule that an element is defined only once can stay as it is. *Answered:* yes. Property-level merging needs the merge base, which a merge driver has (5.3).

7.8. What a bridge between graphs may contain, who owns it, and how it stays valid while the graphs it joins change. *Open, deferred to named graphs.* The spikes measured a file of relationships between owned graphs, with its own owner; the check reported endpoints that no longer existed (5.5). That file is not valid alone, so it is combined by `merge`, not `sum`. What a bridge is as a model of its own, how it records the graphs it joins, and whether a graph may sit in several bridges, are questions for named graphs. Statements that two elements in two graphs are the same thing were not tested.

7.9. How a query sees several graphs: one at a time, as a union, or by following bridges. *Partly answered:* graphs whose identifiers carry their graph's prefix `sum` to a disjoint union with nothing renamed (G2), which Relate loads and queries as one graph, with each element still distinct. Querying one graph at a time, and following bridges between graphs, need named graphs, which are later work.

7.10. Whether annotations stay in the graph of the element they annotate, or become a graph of their own joined by a bridge. *Answered:* a graph of their own fits, with no proposals needed (5.5).

7.11. What the default number of files is, and how file names are derived from identifiers so that they are safe on every file system, including those that ignore case. The measurements point to a few thousand files at 100,000 elements. Two constraints are known: Relate refuses a folder named `nodes` at the top of a store, and relate-gram reads the second dot-separated part of a file name as the gram kind, so `w1.rel.gram` fails to load.

7.12. Whether goal G1 is met when line tools work on a derived stream file rather than on the committed files. *Answered:* no. Deriving the stream needs a tool, and G10 asks for an acceptable result without one, so the direction records G1 as a partial miss (5.1).

7.13. Whether a relationship's type is part of its identity. In Cypher a relationship's type cannot change, which suggests treating a changed type as a deletion and a creation. A type changed on one branch while the other sets a property merges silently, except under owned graphs, which compare relationships as a whole.

7.14. How real agents divide work and resolve conflicts. The swarm measurements used simulated agents, and the conflicts were resolved by a harness that knew the right answer.

7.15. Whether the optional merge driver is worth building, given that hosts do not run it. The prototype, in Python, merged a 100,000-element file with 100 scattered edits per side in 1.25 s, and took 2.4 s per merge on a 6 MB file in the swarm runs. On partition files it cost about 100 ms over plain git when each branch edited one contiguous slice, but up to 23 s per merge when edits were scattered, because git runs it once for every file both sides changed. SPIKE-020's simulation (not validated against real merges) found that 4096 files cut the files both sides change in a 32-writer merge to about a sixth of the count at 256.

7.16. How a database that has the files open learns that a merge or checkout changed them, and whether that is the reload RFC-003 describes. The two differ today: Relate's folder codec reads every file when the database opens and writes the whole graph back at a checkpoint, while RFC-003's reload is an upsert that leaves elements the file does not mention alone.

7.17. How identifiers and partitions fit together. SPIKE-020 measured this on scattered, topic-shaped workloads (50,000 nodes and 50,000 relationships, 32 writers; real git for repartitioning). *Answered:* the layout (ADR-022, which hashes with SHA-256) and identity (ADR-023) took this measured direction; SPIKE-021 repeated the layout measurements at 1M and 10M elements. SPIKE-020's findings:
- the partition is a hash of the identifier, not a prefix of it: hashing gives exactly 256 or 4096 files, evenly filled for readable, minted, time-ordered, writer-prefixed, natural and imported identifiers (largest file 1.2 to 2.4 times the mean), and 4096 refines 256 by taking more bits, while a prefix rule cannot be set to a file count (1,900 to 3,692 files at a target of 4,096 for the readable, writer-prefixed and natural schemes) and its largest file is 3 to 7 times the mean over the files it uses;
- the number of files is fixed when the graph is created, 4096 by default. Moving from 256 to 4096 rewrote every line, grew the repository from 0.8 MB to 14.9 MB, and made a branch edited under the old layout conflict (modify/delete) on all 80 of its files. A change is a flag day: merge every branch first. At 4096 files a 32-writer merge needs about 100 per-file merges against about 600 at 256;
- minted identifiers carry a writer prefix and a random suffix of at least 40 bits (a 24-bit suffix collides with 3% probability at 1,000 writers and 95% at 10,000; 48 bits gives 2e-3 at a million). A counter does not collide but reissues pushed identifiers if its state is lost, which the strict check reports as a duplicate definition. Time-ordered identifiers are excluded: new elements all sort to the end of a file and gave 7 to 88 same-gap insert conflicts against 0 to 3;
- a relationship identifier embeds its source (`source~suffix`), so its file follows from the identifier alone; filing under the source against the minter's own identifier differed by about 10% in files touched;
- natural keys (a uuid, an email, an ISBN) are written as the gram identifier and must be immutable; a changed key is a new element;
- an import derives identifiers from a namespace and the source's own key (a hash of both, or the quoted key). Row numbers kept 1.6% of identifiers across a re-import; content hashes change whenever a record does.
The spike used one synthetic workload shape. Its overlap and insert-conflict counts are simulation estimates that were not checked against real git merges; only the repartitioning result was measured with git. The ADRs should treat the numbers as direction, not as guarantees.

7.18. Whether identity from a property can be part of the storage profile. *Answered (ADR-023, section 2.6):* no. Identity from a property applies to a single file only, and storage writes the natural key as the written identifier; `check --join` keeps refusing the identity-property options (ADR-020). Background: export already writes a configured property's value as the identifier when it is present and unique, so a natural key can be the identifier in the files. Loading does not require that the identifier equal the property, so the two can differ, and cross-file checks then cannot rely on either. One answer is to allow identity from a property in the strict check and report an identifier that differs from the property as an error. SPIKE-020 spot-checked the current behaviour: with identity from a property, a gram identifier still resolves references within its own file, but means nothing in another file, and repeating the property value on a second distinct definition is a duplicate definition; the join check refuses the combination because cross-file references cannot resolve (ADR-020). The direction is that identity from a property is an interchange feature and storage writes the natural key as the identifier (7.17).

7.19. What `merge` does with anonymous elements. *Answered (ADR-024):* they stay distinct, so `merge(part(A)) = A` for every graph and `merge(A, A) = A` for graphs whose elements all have identifiers.

7.20. What `partition` cuts by. *Answered (ADR-024):* a hash, the rule of the layout, as the first scheme. Anonymous nodes go to one fixed part. Other schemes may follow.

7.21. How `sum` renames a colliding identifier. *Answered (ADR-024):* the first input keeps it and later ones get a counter after `#` (`ada#2`). A relationship identifier that embeds a renamed node's follows it. Old identifiers are not recorded. Other strategies may follow.

7.22. What `sum`, `merge` and `partition` do with the header record, the record that may open a file and describes the graph as a whole. *Answered (ADR-024):* `sum` and `merge` unite its keys, `sum` accumulating differing values into a list and `merge` keeping the later one. `partition` keeps it in the layout's root file.

## 8. ADRs

- ADR-020: The Strict Check
- ADR-021: The Canonical Form for Graphs Kept in Files
- ADR-022: Layout for Graphs Kept in Files
- ADR-023: Identity for Graphs Kept in Files
- ADR-024: Composition and Division: sum, merge and part
- [ADR-025](../adr/ADR-025-gram-profiles.md): Gram Profiles

_(populated automatically as `/adr-create` links ADRs to this RFC)_

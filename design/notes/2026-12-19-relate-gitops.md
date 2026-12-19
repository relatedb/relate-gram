# Graphs in git: can gram give Relate a text form that merges well?

Relate (the embedded Cypher graph database at `relatedb/relate`) can keep a database as text files in a folder, and people already keep those folders in git. When two branches stay apart for a long time, which happens all the time when agents do the work, merging them is painful, even in Relate's best text form, the markdown vault. This note explores whether gram, the text notation for graphs that this repository (`relate-gram`) loads into Relate and exports from it, could do better, and how. It binds no decision. It runs in five phases: the problem and the goals (written here first), the workflows and use cases, a survey of systems that already work well with git and with agents, spikes of gram and Relate approaches scored the same way, and a summary that can become the parent RFC for whatever we decide.

Status: phases 1 and 2 written; phases 3 to 5 outlined.

## Contents

1. [The problem and the goals](#1-the-problem-and-the-goals)
2. [Workflows and use cases](#2-workflows-and-use-cases)
3. [Survey of systems that work well with git and agents](#3-survey-of-systems-that-work-well-with-git-and-agents) (outline)
4. [Spikes](#4-spikes) (outline)
5. [Summary for an RFC](#5-summary-for-an-rfc) (outline)

---

## 1. The problem and the goals

### 1.1 Starting points, decided by the project owner

These came from the owner at the start of the exploration. They frame it and are not reopened here.

- **The files are the source of truth.** Relate is a tool for querying the files, not the place where the data lives. Text formats are worth having because people and programs can edit the data directly.
- **Only nodes and relationships are versioned.** Named graphs come later in Relate's roadmap and will cover schema, constraints, indexes and the rest, as more graphs. Whatever we design for one graph should still work when there are several, but here we version only elements.
- **Target size: "spreadsheet sized", about 100,000 elements.** Tens of millions of elements is not a goal.
- **Prefer plain git.** Hand editing must work: people, and tools such as `grep`, `sed`, `cat`, `split`, `head` and `tail`, edit the files directly. Specialized tooling (a merge driver, a semantic diff, a `relate-gram merge` command) is welcome as an upgrade, never as a requirement.
- **Identity is open.** How elements are identified, and what happens when two branches create or rename them, is something to try out and compare in the spikes. Every option is on the table, including asking Relate for changes.
- **This starts as an import and export problem, here.** Gram support is expected to move into Relate once its behavior is well defined. Until then this repository can explore and break things without disturbing Relate's users.

### 1.2 The problem

Relate keeps committed data in one of four forms (Relate's `docs/reference/storage-formats.md`):

| Form | On disk | In git |
| --- | --- | --- |
| Parquet (default) | `manifest.json` plus columnar shards | Binary. git cannot diff or merge it, and nobody can edit it by hand. |
| JSON | `manifest.json` plus one `graph.json` | Text, but one large document that is rewritten whole. Unrelated edits sit near each other and conflict. |
| Markdown vault (Relate ADR-0406, ADR-0460) | one `Label/key.md` file per node: YAML frontmatter for properties, the body for long text, relationships as wikilinks in the source node's frontmatter, regenerated `index.md` and `log.md`, engine state in `.cypherlite/` | The best of the four. Each node is its own file, so edits to different nodes do not touch each other. |
| `.rl` bundle | one zip file | Binary. |

The markdown vault is the best current option, and it still has problems in long-lived branches. We expect these, and the baseline in phase 4 will check each one:

- **Derived files that every checkpoint rewrites.** `index.md` and `log.md` are regenerated from the whole graph. If both branches wrote to the database, both changed these files, and they conflict even when the real edits do not.
- **Engine state next to the data.** The `.cypherlite/` sidecar holds the manifest (with a vault digest, the id counters `next_node_id` and `next_rel_id`, indexes and constraints), the write-ahead log, and the vector embeddings, which never appear in the notes. If it is committed, it conflicts on every merge; if it is not, a fresh clone opens differently from the working copy and must recompute its embeddings. (Section 1.8 discusses where vectors should live.)
- **Relationships live in one end's file.** A relationship is a wikilink in the source node's frontmatter, in a sorted list under its type. Two branches that each add a relationship from the same node edit neighboring lines of the same list, which git reports as a conflict although the edits are independent.
- **Identity is the file path.** A node's identity is its label folder plus its key, which is also its file name. Renaming a key is a file rename plus an edit to every file that links to it. A rename on one branch and an edit on the other give a conflict git cannot describe.
- **Clean merges that are wrong.** git merges text, not graphs. A merge with no conflict can still leave a link to a node the other branch deleted, two nodes with keys that differ only in case, or a duplicate relationship.

These are not specific to markdown. Any text form has to decide how many files to write, how to order what is inside them, how elements are identified, and what is derived and what is stored. Each of those decisions either avoids conflicts or creates them.

**Why this is pressing now: agents make divergence normal.** One person editing a knowledge base rarely keeps a branch open for weeks. Agents do it all the time: many agents each take a branch, a worktree or a slice of the data, work for a while, and hand back their changes to be combined. The more agents there are, the more branches, and the longer they stay apart before they meet.

**The tension.** Several databases now offer git-style branching and merging inside the database, per row or cell (Dolt and TerminusDB are the best-known; the survey in phase 3 covers them). Relate could do the same. But then the files would be the database's private storage, written only by the database. Editing them by hand would no longer be safe, and they might as well be binary. **We want both: files that people and ordinary tools can edit directly, and merges that understand elements and properties, at least as well as git, and better with optional tooling.**

### 1.3 Five layers of the problem

Any approach makes a choice in each of these layers. Keeping them apart lets us see what gram changes and what it leaves alone. Gram is mostly an answer to the first and fifth layers, and it could win there and still fail in another.

1. **Layout.** How the data is written: how many files and how they are split (one file, one per label, one per element, shards), the order of elements and of properties inside them, how much fits on one line, and whether a canonical form exists, so that loading and exporting an unchanged graph gives the same bytes.
2. **Identity.** How an element is named so that both branches mean the same element: a written identifier (gram's identifier, kept by Relate as `@id`), a key property, a content hash, a generated unique identifier, or the file path. It also decides what happens when two branches create elements at the same time, or one renames what the other edits.
3. **Merge.** What does the combining: plain git's line merge, a git merge driver that understands the format (set in `.gitattributes`), a semantic three-way merge in a dedicated command, or structures designed to merge without conflicts (CRDTs).
4. **Workflow.** Who writes the files and when: people and tools editing them directly; Relate exporting after Cypher writes; or both. It also covers how Relate reads the files: loading all of them every time, or reloading only what changed.
5. **Composition.** How one graph is assembled from several parts that can be written apart and kept apart. relate-gram has started on this and plans more:
   - **Overlays.** Annotations (RFC-008, ADR-019) attach a record to an element from outside, and load as `@`-typed relationships beside it. Kept in their own files, annotations become an overlay graph on a base graph: an agent can add provenance, review notes or classifications without touching the lines that define the elements.
   - **Named graphs** (RFC-003, behind `RELATE_PREVIEW=ontology`). One database holds several graphs, with membership recorded per element. Each agent, source or branch could write its own named graph, combined later.
   - **Graph bridges** (planned, not yet written up). Relationships that join elements of different graphs, kept apart from both.

   Composition can avoid conflicts rather than resolve them. Two agents who add to separate overlays or separate graphs never edit the same lines. The cost moves to reading: the graph you query is the combination, and something has to define how the parts combine.

### 1.4 Goals

Each goal is something an approach can be checked against. Section 1.6 turns them into the scoring rubric.

**G1. Hand-editable with ordinary tools.** One element is readable and editable without special software. `grep` finds an element by identifier, label or property value; `sed` changes a property; `head` and `tail` show whole, valid elements; `wc -l` counts something meaningful. Every tool here works on lines, so this means each element takes a small, predictable number of lines (ideally one).

**G2. Composable.** Joining valid files gives a valid file whose graph is the union of theirs: `cat a.gram b.gram > all.gram` just works. Today it does not when both files start with a header record (see `2026-12-08-gram-cli-ideas-from-demos.md`, idea 1).

**G3. Divisible.** Any valid file can be split into valid files at element boundaries, by `split -l`, by label, by identifier range or any other rule, and the pieces still load. References from one piece to an element defined in another must resolve when the pieces are loaded together and be reported clearly when they are loaded alone.

**G4. Mergeable.** A three-way merge of two branches:
- **G4a. No false conflicts:** edits that are independent in the graph (different elements, different properties of one element, different relationships from one node) merge with no conflict.
- **G4b. No silent damage:** a merge with no conflict gives a valid file whose graph is what both sides meant. No duplicate definitions, no dangling references, no element defined twice by accident.
- **G4c. Real conflicts are legible:** when both sides really did change the same thing (the same property of the same element, or one deleted what the other edited), the conflict is small and shows enough to resolve it by hand or by an agent.

**G5. Small, local diffs.** A change to one property is a one-line diff. A change to one element touches only that element's lines. Nothing else in the files moves: no renumbering, no reordering, no regenerated views.

**G6. Stable canonical form.** Exporting is deterministic. Loading and exporting an unchanged graph returns the same bytes. A graph that changed a little exports to text that changed a little, so a Cypher write followed by an export gives a diff a reviewer can read.

**G7. Parallel agents.** Many agents can work on one graph at once: each takes a part, works apart, and returns changes that combine cheaply. The cost of combining grows with the size of the changes, not with the size of the graph or the number of agents. What "many" should mean comes from the survey in phase 3; the working assumption is that today's frontier of agent swarms will become ordinary.

**G8. Queryable from the files.** Since the files are the truth, Relate must be able to query them without a separate import step that someone has to remember to run. At 100,000 elements, loading must be fast enough to run on every invocation, or Relate must reload only what changed.

**G9. Full fidelity.** Everything Relate stores on nodes and relationships survives the round trip: several labels, one type per relationship, relationship properties, every supported value (the nine typed tags of ADR-011 and ADR-014 included), and several relationships of one type between the same two nodes.

**G10. Plain git first, tooling as an upgrade.** Each of G1 to G9 is judged first with plain git and standard Unix tools. Tooling can improve a score but must not be needed to reach an acceptable one. Files written with tooling stay editable without it.

### 1.5 Non-goals

- Versioning schema, constraints, indexes or the ontology. They become graphs later; we only make sure nothing here prevents it.
- Graphs much bigger than 100,000 elements. Our choices should degrade gracefully past that point, but not at the cost of the target size.
- Replacing Relate's storage engine, its write-ahead log or its Parquet default. This is about the text form that lives in git.
- A conflict-free, real-time collaboration system. Merges happen at branch boundaries, not on every keystroke.
- Deciding now whether gram replaces the markdown vault. Markdown is a candidate in the spikes, and the outcome may be that the two work together (for example, gram for structure and markdown for long text).

### 1.6 Scoring rubric

Each criterion is scored from 0 to 3 for every surveyed system (phase 3) and every spike (phase 4). The meaning of each score is fixed before scoring begins; phase 2 fills in the exact scenario each criterion is measured with.

- **3:** meets the goal with plain git and standard tools.
- **2:** meets the goal only with optional tooling, or with plain git under a convention people must remember to follow.
- **1:** partly meets it: some cases work, others fail in a known way.
- **0:** does not meet it, or meeting it requires giving up editing by hand.

| # | Criterion | Goal | Measured by |
| --- | --- | --- | --- |
| R1 | False conflicts | G4a | The independent-edit merge scenarios: how many conflict. |
| R2 | Silent damage | G4b | The merge scenarios: how many merge cleanly into an invalid file or a wrong graph. |
| R3 | Conflict legibility | G4c | The real-conflict scenarios: size of the conflict, and whether it shows which element and property are in conflict. |
| R4 | Line tools | G1 | A fixed set of tasks with `grep`, `sed`, `head`, `tail`, `wc`: how many give a correct, valid result. |
| R5 | Composition | G2 | `cat` of valid files: valid output with the union graph. |
| R6 | Division | G3 | `split -l` and splitting by label and by identifier: every piece loads, and the pieces loaded together give the whole. |
| R7 | Diff locality | G5 | Lines changed per one-property edit, one-element edit, one-relationship edit. |
| R8 | Canonical stability | G6 | Load and export unchanged: identical bytes. A Cypher edit followed by export: diff size against the size of the edit. |
| R9 | Concurrent identity | open | Two branches create elements; one branch renames what the other edits: collisions, and whether git or tooling can resolve them. |
| R10 | Parallel agents | G7 | N agents each change a slice; time and conflict count to combine, as N grows. |
| R11 | Query from files | G8 | Load time at 100,000 elements; time to reflect a one-file change. |
| R12 | Fidelity | G9 | The round-trip conformance cases (`conformance/`), plus the cases each layout adds. |
| R13 | Size in git | target size | Bytes on disk, file count, `git diff` and `git log -p` time, and repository growth over a run of edits at 100,000 elements. |

R10 depends on the scale chosen in phase 3. R9 scores the consequences of each identity scheme, not the scheme itself, since identity is what the spikes compare.

### 1.7 Questions phase 1 leaves open

- What counts as "the same element" across branches (layer 2). Deliberately open.
- Whether a relationship should be stored with one end, both ends, or by itself. This decides whether two branches adding relationships from one node touch the same lines.
- Whether long text belongs in the same file as structure (markdown bodies, ADR-0460) or beside it.
- Whether the canonical form is enforced (a check in CI, a normalizing `pre-commit` hook) or only produced by export.
- How large "massive" is for agent swarms (phase 3).
- Which of the vault problems in 1.2 actually occur. The baseline in phase 4 measures all four of Relate's current forms first, so we know what we are improving on.
- How the parts of a composed graph combine (layer 5): what an overlay may say about an element it does not define, how a bridge refers into two graphs, and which part wins when two say different things.
- How to keep vectors and other opaque values from spoiling the files for everything else (1.8).

### 1.8 Opaque values: vectors

Gram can carry float vectors, with the `embedding` tag (ADR-014), and Relate stores them as ordinary properties. We keep that support. A vector is also the clearest example of an **opaque value**: one that nobody reads or edits by hand, that a tool writes, and that is large. Long base64 strings and machine-generated hashes behave the same way.

**A view to keep in mind.** The project owner's position is that most embeddings do not belong in the data at all. An embedding computed from an element's own text by a model is part of an index, like a full-text index. The schema should declare it (the source properties and the model), and queries should use it through predicates, such as similarity to a piece of text, without seeing a vector. Several systems already work this way: Timescale's pgai Vectorizer, Elasticsearch's `semantic_text`, Vespa's embedders, Weaviate's vectorizers, and the embedding functions of LanceDB and Chroma. Vectors that are not computed from the element, such as graph embeddings learned from structure or vectors from a pipeline that cannot be rerun, are the only copy of their information, so they are data. That view is a direction for Relate, not something gram decides. Here, the question is what inline vectors cost the files when they are present.

**Drawbacks of opaque values in the files:**

- **Size.** A 1,536-dimension vector written as text takes about 18 KB, so 100,000 elements with one vector each come to nearly 2 GB. Even at 384 dimensions, a graph of the target size is mostly vector. git also compresses changed floats poorly, so the repository grows with every re-embedding.
- **Diff noise.** Changing the model, or re-embedding after a small text edit, changes every affected vector completely. A one-word edit to a summary becomes a diff dominated by a line of numbers.
- **Merge conflicts.** If both branches re-embed, every re-embedded element conflicts, though neither side's change is meaningful to a person.
- **Silent staleness.** Editing a property by hand, such as `sed` on a summary, leaves its vector describing the old text. Nothing in the file says the two no longer match. This is the worst of the drawbacks when the files are the truth and hand editing is the point.
- **Line tools.** `grep` for a number matches inside vectors, `head` and `tail` show mostly numbers, and every tool slows down in proportion to the size of the files.
- **Exact text.** A float must be written the same way every time (the shortest form that reads back as the same value), or an unchanged vector shows up as a change.
- **Exposure.** Text can partly be recovered from its embedding, so a vector can leak the content it was computed from.

**Mitigations to try in the spikes:**

- **A strict line-width limit in the canonical form.** The canonical form gets a maximum line width. Any property whose text would push an element past it moves to its own line, indented under the element. A vector is then always one line of its own: a re-embedding changes that one line and nothing else, `grep -v` on indented lines hides it, and the rest of the element stays one short line. The cost: an element is no longer always one line, which matters for G1 (line tools), G3 (`split -l`) and `head` and `tail`. The rule must be exact, so that every writer breaks lines in the same places.
- **Opaque values last.** In canonical order, opaque properties come after all others, so the readable part of the element comes first.
- **Recording what the vector came from.** Store the model and a hash of the source text beside the vector, so a check can find stale vectors after a hand edit.
- **A merge rule for vectors.** A merge driver could resolve a conflict between two vectors by recomputing from the merged text rather than asking a person, when the model is available.
- **Vectors beside the files.** Write vectors to a separate file or a cache keyed by model and source hash, referenced from the element or rebuilt from the index declaration. This is the owner's view turned into a layout, and it can be compared with inline vectors on the same rubric.

---

## 2. Workflows and use cases

This section describes who changes a graph kept in git, how, and what a correct merge means for each of them. It ends with a suite of merge scenarios. The suite is defined as graph operations, not as edits to one format, so that every surveyed system and every spike can be run through the same cases (1.6).

### 2.1 Where relate-gram stands today

Today gram is an import and export format, not a store Relate reads directly:

- `relate-gram load people.gram --db ./people` builds a Relate database in a separate folder, and `relate query --database ./people` queries it (`docs/quickstart.md`). The gram files are the truth only if someone remembers to load them again after they change.
- `export` writes every node, then every relationship, each in the order of Relate's internal ids (`src/export.rs`). Internal ids follow the order elements were created in, so an element keeps its place from one export to the next, and **new elements always go at the end of their section**.
- An element without an identifier gets one at export: `n0…` for nodes, `r0…` for relationships, numbered in that same order (CLAUDE.md, export modes). Demo 02 shows a relationship created through Cypher appearing as `r3`.
- `normalize` rewrites hand-written text in the canonical form, so files edited by hand and files written by `export` have the same shape (demo 02).
- `cat` of files without a header record is a valid file, and references resolve across the pieces. A reference to an element that a later file defines loads a placeholder and a warning (demo 05).

Two of these are merge hazards we expect the baseline to confirm:

- **The end of each section is a hotspot.** Two branches that each add elements both append at the same place. git sees two insertions at one point and reports a conflict, though the additions are independent.
- **Generated identifiers collide.** Two branches that each create one anonymous relationship both export it as the next free number, such as `r3`. If the elements differ, the merge conflicts. If they happen to land on different lines, the merge is clean, but the file now defines `r3` twice, and relate-gram rejects it (a second definition is an error).

### 2.2 Actors

| Actor | Changes the graph by | Cares most about |
| --- | --- | --- |
| **Editor** | editing files by hand in an editor | readable text; edits that survive the next export |
| **Reviewer** | reading diffs in a pull request | small, local, legible diffs |
| **Script** | `grep`, `sed`, `awk`, `cat`, `split`, small programs | line-oriented, predictable text |
| **Agent** | text tools on the files, or Cypher through Relate | being able to do both; changes that merge |
| **Swarm** | a coordinator splits work among many agents and combines their results | cheap division and cheap combination, at scale |
| **Generator** | regenerating part of the graph from another source (a code indexer, an importer, an embedding model) | regeneration that does not destroy what people added |
| **CI gate** | `relate-gram check`, tests, a normalizing hook | a fast, deterministic verdict on every commit |
| **Relate** | answering Cypher queries over the files; writing through Cypher | loading the files quickly and exactly |

### 2.3 Operations

A format-neutral vocabulary of what can happen to a graph. The use cases and the scenario suite are written in these terms.

- **Element operations:** create a node; create a relationship; delete a relationship; delete a node with its relationships; set a property; remove a property; add or remove a label; change a relationship's type (in Cypher, a delete and a create); move a relationship's endpoint.
- **Identity operations:** rename an identifier; change a key property; merge two nodes into one (deduplication); split one node into two.
- **Bulk operations:** import many elements; regenerate a subgraph from its source; recompute an opaque value on many elements (re-embedding, 1.8).
- **Composition operations:** annotate an element in an overlay; add an element to a named graph; bridge two graphs (1.3, layer 5).
- **File operations:** join files (`cat`); split a file (`split`, or by label, identifier range or graph); move an element from one file to another; reorder; normalize.

### 2.4 Workflow families

Grouped by who writes the files. One project often uses several.

- **W1. File first.** People, scripts and agents edit the files; Relate only reads them to answer queries. Variants: by hand, by script, by an agent using text tools. Depends on: G1 (line tools), G8 (querying the files without a manual import).
- **W2. Relate first.** Changes are made in Cypher; Relate exports to the files after each change or at commit time. The text is always canonical, and nobody edits it by hand, though everybody reads it. Depends on: G5 and G6 (an export that changes as little as possible).
- **W3. Mixed.** Hand edits and Cypher writes in the same branch. The export after a Cypher write must not undo or reshape hand-written text: either hand-written text is already canonical (enforced by a hook or by `normalize`), or export preserves what it did not change.
- **W4. Generated plus curated.** A generator owns part of the graph and rewrites it on its own schedule. People and agents add to it: notes, classifications, corrections, links. Regenerating must not destroy those additions, and an addition attached to something the generator removed must be reported, not lost. This is where overlays come in (layer 5).
- **W5. Partitioned.** The graph is divided on purpose into parts written separately: files, named graphs, overlays. Each part has one writer at a time, so parts rarely conflict. The parts are combined when the graph is read, and the hard questions move to that combination: references across parts, two parts saying different things about one element.

A second axis is **how Relate reads the files**. It can load all of them for each query, keep a database that is rebuilt when files change, or reload only the files that changed. Any choice works for W2. W1 and W5 need the files read every time, or else a cache that cannot go stale.

### 2.5 Use cases

Each use case names its actors and workflow, how its branches diverge, what a correct merge is, and the criteria (1.6) it puts under the most strain.

**UC1. A team knowledge base.** Several people keep a graph of people, projects, decisions and documents (W1, with some W2). Branches are pull requests, open from a day to a few weeks. Typical changes: a status changes, a person joins a project, a decision is recorded with links to what it affects. *Correct merge:* every independent change kept; two people changing the same status see one small conflict naming the element and the property. *Strain:* R1, R3, R4, R7.

**UC2. A codebase context graph.** A generator indexes a code repository into a graph of modules, functions and calls on every commit. People and agents add notes, ownership, risk ratings and links to issues (W4). Branches follow the code's branches, so the generated part diverges as the code does. *Correct merge:* the generated part matches the merged code, which means regenerating it, not merging its text; additions survive; an addition attached to a function that no longer exists is reported. *Strain:* R2, R7, R9 (functions renamed in code), composition.

**UC3. Agents cleaning data.** Several agents each take a kind of problem in an imported graph: one normalizes dates, one fills missing properties from another source, one finds and merges duplicate people (W1 or W2, by agent). Each works on its own branch for hours. *Correct merge:* all fixes kept. Where the deduplication agent merged two nodes another agent edited, the edits move to the surviving node, or there is a conflict, never a silent loss. *Strain:* R1, R2, R9.

**UC4. A swarm dividing and combining work.** A coordinator splits a large task over a graph into work items, each a subgraph or a set of elements, and hands each to an agent. Agents extend and change their part, and some reach across into other parts. The coordinator combines the results continually. The number of agents is the frontier number from phase 3, assumed to keep growing. *Correct merge:* combining is cheap and mostly automatic, and its cost grows with the size of the changes, not with the number of agents or the size of the graph. Work that crossed a boundary is detected. *Strain:* R5, R6, R10, R13.

**UC5. A long-running research branch.** One person or agent explores a hypothesis on a branch for weeks, restructuring part of the graph, while main keeps changing, including renames and deletions. The branch is rebased or merged from main several times. *Correct merge:* each catch-up shows only the real conflicts, and the same conflict is not resolved twice. *Strain:* R1, R3, R9.

**UC6. A bulk import beside hand edits.** One branch imports 50,000 elements from CSV or JSON Lines (demos 06 and 07). Main keeps receiving hand edits. *Correct merge:* the import lands without conflicts against unrelated hand edits; the diff is the import, not a reshuffle of the existing text; the repository grows by about the size of the new data. *Strain:* R7, R8, R13.

**UC7. Reviewing a graph change.** A reviewer reads a pull request that changes the graph, from either W1 or W2. *Correct review:* each change is a small hunk that says which element changed and how, and a reviewer can approve without loading the graph. Specialized tooling (a semantic diff listing elements added, removed and changed) is an upgrade on top. *Strain:* R7, R8, R3.

**UC8. Re-embedding.** A generator recomputes vectors for every element after a model change, on one branch, while other branches edit text (1.8). *Correct merge:* text edits are kept, and the vectors of elements whose text changed are recomputed or marked stale, never kept silently wrong. *Strain:* R1, R2, R13.

**UC9. Annotations from many sources.** Many agents add provenance, review verdicts and classifications to elements of a shared base graph, as gram annotations (ADR-019), at the same time. *Correct merge:* all annotations kept, including several on one element; an annotation whose element was deleted is reported. *Strain:* R1, R10, composition.

**UC10. A fork kept in step with its source.** A team forks a published dataset, changes it locally, and pulls in new versions of the original from time to time, as with a vendor branch. *Correct merge:* upstream changes apply except where they touch local changes, and those few are listed. Identifiers stay stable across versions of the source, or the merge is meaningless. *Strain:* R1, R9, R3.

### 2.6 The merge scenario suite

The use cases are too broad to measure directly. Each scenario below is a small, exact case drawn from them.

**Form.** A scenario has a base graph, operations on branch A, operations on branch B (both in the vocabulary of 2.3), and an expected outcome:
- **clean**, with the expected merged graph;
- **conflict**, naming the element and the property, or the element, in conflict;
- **either**, where two results are acceptable if the merge says which it chose.

The base and the expected graph are written in gram. That is only how the suite is written down: an adapter for each format or system under test turns the base into its own form and applies the operations its own way.

**Two ways to apply operations.** Every scenario runs twice where the format allows:
- **Text mode:** each operation is a minimal text edit, as a person or `sed` would make it. A new element goes either at the end of the file or at its place in canonical order; both placements are tried, since people do both.
- **Export mode:** each operation is a Cypher statement, followed by the format's own export.

**Run.** The harness creates a git repository with the base, makes the two branches, applies the operations, commits, merges with plain `git merge`, then again with any optional tooling under test, and loads the result.

**Classification of each run:**

| Result | Meaning | Counts toward |
| --- | --- | --- |
| clean and correct | merged without conflict; loaded graph equals the expected graph | good |
| clean and wrong | merged without conflict, but the result does not load, or loads to a different graph | R2 (silent damage) |
| expected conflict | a conflict where the scenario expects one; its size and clarity recorded | R3 (legibility) |
| false conflict | a conflict where the scenario expects a clean merge | R1 |

Graphs are compared the way the conformance runner already compares them (`conformance/`): the same elements, identifiers, labels and properties.

#### A. Independent changes (expected: clean)

| # | Base | Branch A | Branch B |
| --- | --- | --- | --- |
| A1 | nodes x, y | set property on x | set property on y |
| A2 | node x | set property p on x | set property q on x |
| A3 | node x | set property on x | add a label to x |
| A4 | nodes x, y | create node a | create node b |
| A5 | node x, nodes t1, t2 | create relationship x→t1 | create relationship x→t2 (same type) |
| A6 | nodes x, y | create relationship x→y | create another relationship x→y, same type, different properties |
| A7 | nodes x, y | create relationship x→y | set property on y |
| A8 | x and y adjacent in canonical order | set property on x | set property on y |
| A9 | 1,000 nodes | create 1,000 nodes | create 1,000 other nodes |
| A10 | x and y adjacent | delete x with its relationships | set property on y |
| A11 | node x with p and q | remove p | set q |
| A12 | node x | set p = 1 | set p = 1 (the same change) |

#### B. Real conflicts (expected: conflict)

| # | Base | Branch A | Branch B |
| --- | --- | --- | --- |
| B1 | node x | set p = 1 | set p = 2 |
| B2 | node x | delete x | set property on x |
| B3 | nodes x, y | delete y | create relationship x→y |
| B4 | (empty) | create node a {p: 1} | create node a {p: 2} (same identifier, different content) |
| B5 | relationship r: x→y of type T | change r's type to U | set property on r |
| B6 | relationship r: x→y | move r's end to z | move r's end to w |

B3 is the most important of these. A merge that keeps both sides produces a relationship to a node that no longer exists. If plain git merges it cleanly, that is silent damage (R2).

#### C. Identity (expected outcome depends on the identity scheme; recorded, then scored by R9)

| # | Base | Branch A | Branch B |
| --- | --- | --- | --- |
| C1 | nodes x, y | create an anonymous relationship x→y | create an anonymous relationship y→x |
| C2 | node x | rename x to x2 | set property on x |
| C3 | nodes x, y | rename x to x2 | create relationship y→x (by the old name) |
| C4 | (empty) | create node for "Ada Lovelace" as ada | create node for "Ada Lovelace" as lovelace |
| C5 | nodes x, x' (duplicates) | merge x' into x | set property on x' |
| C6 | node x, identified by key property `email` | change x's email | set another property on x |

C1 exercises the generated identifiers of 2.1 directly. C4 is not a merge failure: two identities for one real thing is a data problem. What we record is whether anything can notice it.

#### D. Files and tools (one branch unless stated; scored by R4, R5, R6)

| # | Action | Passes when |
| --- | --- | --- |
| D1 | `cat` N valid files | the output is valid and loads to the union |
| D2 | `split -l` a file into pieces | each piece loads, or fails only on references to other pieces; all pieces together load to the whole |
| D3 | split by label, and by identifier range | as D2 |
| D4 | `grep` by identifier, by label, by property value | each match is a whole element, and every element that should match does |
| D5 | `sed` to change a property on every node with label L | the result is valid and changed exactly those nodes |
| D6 | `head -n` and `tail -n` | the output is valid |
| D7 | two branches: A moves element x to another file; B sets a property on x | expected: clean, with the property on x in its new file |
| D8 | two branches: two agents annotate x in separate overlay files; a third branch deletes x | expected: both annotations kept, and the orphaned ones reported |

#### E. Canonical form and diffs (scored by R7, R8)

| # | Action | Measured |
| --- | --- | --- |
| E1 | load and export an unchanged graph | identical bytes |
| E2 | `normalize` a hand-written file | the diff, and whether a second `normalize` changes anything |
| E3 | one property set through Cypher, then export | lines changed |
| E4 | one node created through Cypher, then export | lines changed, and where the new node lands |
| E5 | hand edits, then a Cypher write, then export | whether hand-written text not touched by the write is kept |

#### F. Opaque values (scored by R1, R2, R13; 1.8)

| # | Base | Branch A | Branch B | Expected |
| --- | --- | --- | --- | --- |
| F1 | 1,000 nodes with text and vectors | recompute every vector | edit text on 10 nodes | clean; the 10 vectors recomputed or marked stale |
| F2 | as F1 | recompute with model M1 | recompute with model M2 | conflict, or a recorded choice of one model |
| F3 | as F1 | `sed` edit to one node's text | (none) | the stale vector is detectable |

#### G. Scale and swarms (scored by R10, R11, R13)

| # | Setup | Measured |
| --- | --- | --- |
| G1 | 100,000 elements; N agents each change a disjoint slice on their own branch; merged one after another into main, for N = 2, 8, 64, and the frontier number from phase 3 | conflicts and total merge time, as N grows |
| G2 | as G1, with slices overlapping by 1%, 10% | conflicts, and whether they are all real |
| G3 | 100,000 elements | time to load for a query; time to reflect a change to one file |
| G4 | 1,000 commits of small edits to a 100,000-element graph | repository size and `git log -p` time |

#### Which scenarios measure which criteria

| Criterion | Scenarios |
| --- | --- |
| R1 False conflicts | A1–A12, D7, D8, F1 |
| R2 Silent damage | all of A and B (clean results checked against expected), B3 above all, C1, F1, F3 |
| R3 Conflict legibility | B1–B6, F2 |
| R4 Line tools | D4, D5, D6 |
| R5 Composition | D1, D8 |
| R6 Division | D2, D3 |
| R7 Diff locality | E3, E4, A-series diffs |
| R8 Canonical stability | E1, E2, E5 |
| R9 Concurrent identity | C1–C6 |
| R10 Parallel agents | G1, G2 |
| R11 Query from files | G3 |
| R12 Fidelity | the existing round-trip conformance cases, plus new cases for each layout |
| R13 Size in git | G4, A9, F1 |

### 2.7 What phase 2 suggests before any measurement

- **Many conflicts are about position, not content.** A4, A5, A9 and the import in UC6 all add elements, and in an ordered text file all additions compete for a place. Layouts that give each element a place that depends only on the element itself (sorted by identifier, one file per element, or a file chosen by hashing the identifier) remove that competition. Layouts that append do not.
- **The worst failures are the clean ones.** B3, C1 and D7 can all merge with no conflict and a wrong result. Plain git cannot catch them, because they are graph properties, not text properties. A `relate-gram check` after every merge (as a CI gate or a post-merge hook) can catch them without being needed to make the merge happen. That fits the "plain git first, tooling as an upgrade" rule (G10).
- **Generated content should be regenerated, not merged** (UC2, UC8). That argues for keeping generated and curated content in separate parts (W4, layer 5), so that a merge never has to combine the two in one line.
- **Identity decides the C series and much of B.** The phase 4 spikes should cross each layout with several identity schemes, not fix one in advance.

## 3. Survey of systems that work well with git and agents

*Outline.*

Each system scored on the rubric in 1.6, with notes on what it teaches about each of the five layers.

- Databases with their own branches and merges: Dolt, TerminusDB, Kart.
- Text kept in git for agents: Beads (JSON Lines).
- Notes and knowledge bases: Obsidian, Logseq, Org-roam, Open Knowledge Format (OKF).
- RDF kept in git: canonical Turtle and N-Triples, ontology repositories built with ROBOT.
- Schemas as code: Atlas, Prisma.
- Merging without conflicts: Automerge, Loro.
- Version control that treats conflicts as data: Jujutsu, Pijul.
- Structure-aware merge and diff: Mergiraf, difftastic.
- A short survey of the frontier of agent swarms: how many agents, how they divide and combine work, so that G7 and R10 have a number.

## 4. Spikes

*Outline.*

Each spike is its own `design/spikes/SPIKE-NNN-*/SPIKE.md`, scored with the same rubric and scenario suite.

- Baseline: Relate's JSON and markdown forms (and the Parquet and bundle forms for completeness), through the scenario suite.
- Gram layouts: one file; one element per line in canonical order; one file per label; one file per element; relationships kept with their source, by themselves, or in both ends' files.
- Identity schemes: written identifiers, key properties, content hashes, generated unique identifiers.
- Merge tooling as an upgrade: a gram-aware git merge driver; a semantic `relate-gram merge`.
- Composition: annotations kept as an overlay graph in their own files; one named graph per agent or source; bridges between graphs; and how each combines into the graph that is queried.
- Opaque values: inline vectors under a strict line-width limit, against vectors kept beside the files, with a stale-vector check.
- Combinations with markdown: gram for structure, markdown for long text.
- What Relate might need to change, recorded as requests rather than assumed.

## 5. Summary for an RFC

*Outline.* The scores side by side, what each layer's best choice was and why, the open questions left, and a recommended problem statement and candidate directions for the follow-up RFC.

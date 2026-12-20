# Graphs in git: can gram give Relate a text form that merges well?

Relate (the embedded Cypher graph database at `relatedb/relate`) can keep a database as text files in a folder, and people already keep those folders in git. When two branches stay apart for a long time, which happens all the time when agents do the work, merging them is painful, even in Relate's best text form, the markdown vault. This note explores whether gram, the text notation for graphs that this repository (`relate-gram`) loads into Relate and exports from it, could do better, and how. It binds no decision. It runs in five phases: the problem and the goals (written here first), the workflows and use cases, a survey of systems that already work well with git and with agents, spikes of gram and Relate approaches scored the same way, and a summary that can become the parent RFC for whatever we decide.

Status: all five phases written; the spikes are SPIKE-010 to SPIKE-019.

## Contents

1. [The problem and the goals](#1-the-problem-and-the-goals)
2. [Workflows and use cases](#2-workflows-and-use-cases)
3. [Survey of systems that work well with git and agents](#3-survey-of-systems-that-work-well-with-git-and-agents)
4. [Spikes](#4-spikes)
5. [Summary for an RFC](#5-summary-for-an-rfc)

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
5. **Composition.** How one dataset is assembled from graphs written apart and kept apart. Two models must not be confused:
   - **Separate graphs joined by bridges.** This is the model relate-gram plans.
     - A graph is complete in itself. It has its own writers and its own files, and inside it the one-definition rule holds (ADR-001, ADR-004).
     - Named graphs (RFC-003, behind `RELATE_PREVIEW=ontology`) hold the graphs, so an element is named by its graph and its identifier.
     - A **bridge** (planned, not yet written up) is a graph of its own whose relationships join elements of other graphs.
     - Nothing is combined property by property, so no value "wins" over another. A query reads one graph, or follows a bridge from one graph to another.
   - **One graph with inline overlays.** Several files make statements about the same elements, and a precedence rule decides which value appears in a single merged view. This is how Universal Scene Description (USD) layers and Kustomize overlays work. It is surveyed in 3.4 for what it teaches, but it is not the model planned here.

   Annotations (RFC-008, ADR-019) can go either way. Today they load inline, as `@`-typed relationships in the annotated element's own graph. Kept as a graph of their own, they would be an annotation graph plus a bridge to the elements they annotate. Phase 4 should compare the two.

   Separate graphs avoid conflicts rather than resolve them: with one writer per graph, writers never edit the same lines. The difficulty moves to the bridges, because a bridge refers to elements in graphs it does not own, and those graphs may rename or delete them.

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

*SPIKE-017 measured this (4.9).* A gram folder codec for Relate 1.7 opened 100,000 elements in 1.2 s with no import step; a one-file change costs a full open.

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

R10 uses the scale chosen in phase 3: N = 32 today, 1,000 at the frontier, 10,000 as a stress test (3.5). R9 scores the consequences of each identity scheme, not the scheme itself, since identity is what the spikes compare.

### 1.7 Questions phase 1 leaves open

- What counts as "the same element" across branches (layer 2). Deliberately open.
- Whether a relationship should be stored with one end, both ends, or by itself. This decides whether two branches adding relationships from one node touch the same lines.
- Whether long text belongs in the same file as structure (markdown bodies, ADR-0460) or beside it.
- Whether the canonical form is enforced (a check in CI, a normalizing `pre-commit` hook) or only produced by export.
- How large "massive" is for agent swarms (phase 3).
- Which of the vault problems in 1.2 actually occur. The baseline in phase 4 measures all four of Relate's current forms first, so we know what we are improving on.
- What a bridge may contain (layer 5): only relationships between elements of other graphs, or also statements that two elements, in two graphs, are the same thing.
- How a query sees several graphs: one at a time, as a union, or by following bridges explicitly.
- Who owns a bridge, how it stays valid while the graphs it joins rename and delete elements, and how a bridge endpoint that no longer exists is reported.
- Whether annotations stay inline in the annotated graph (ADR-019) or become a graph of their own with a bridge.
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

*SPIKE-016 measured these (4.8).* gram's `embedding` value is base64 of SafeTensors, so a 1,536-dimension `F32` vector is about 8.5 KB, not 18 KB, and the exact-text drawback does not arise: every vector came back byte for byte. A line-width limit did not prevent conflicts. Provenance, vectors off the readable line, and a cache keyed by model and source text did.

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
- **Composition operations:** annotate an element; add an element to a named graph; join elements of two graphs with a relationship in a bridge (1.3, layer 5).
- **File operations:** join files (`cat`); split a file (`split`, or by label, identifier range or graph); move an element from one file to another; reorder; normalize.

### 2.4 Workflow families

Grouped by who writes the files. One project often uses several.

- **W1. File first.** People, scripts and agents edit the files; Relate only reads them to answer queries. Variants: by hand, by script, by an agent using text tools. Depends on: G1 (line tools), G8 (querying the files without a manual import).
- **W2. Relate first.** Changes are made in Cypher; Relate exports to the files after each change or at commit time. The text is always canonical, and nobody edits it by hand, though everybody reads it. Depends on: G5 and G6 (an export that changes as little as possible).
- **W3. Mixed.** Hand edits and Cypher writes in the same branch. The export after a Cypher write must not undo or reshape hand-written text: either hand-written text is already canonical (enforced by a hook or by `normalize`), or export preserves what it did not change.
- **W4. Generated plus curated.** A generator owns part of the graph and rewrites it on its own schedule. People and agents add to it: notes, classifications, corrections, links. Regenerating must not destroy those additions, and an addition attached to something the generator removed must be reported, not lost. This is where separate graphs come in: the generator writes its own graph, the additions live in another, and a bridge joins them (layer 5).
- **W5. Partitioned.** The data is divided on purpose into parts written separately: files within one graph, or separate graphs joined by bridges. Each part has one writer at a time, so parts rarely conflict. The hard questions move to the boundaries: references from one file to another, and bridges that refer to elements of graphs they do not own. Section 2.8 takes this further, with an owner per graph and proposals across the boundaries.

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
| D8 | two branches: two agents annotate x in separate files (inline annotations, or annotation graphs bridged to x); a third branch deletes x | expected: both annotations kept, and the orphaned ones reported |
| D9 | two branches: A deletes x from graph G; B adds a relationship to G's x in bridge K | expected: clean text merge; the bridge endpoint that no longer exists is reported |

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
| G1 | 100,000 elements; N agents each change a disjoint slice on their own branch; merged into main one after another and as a tree, for N = 2, 32, 1,000 and 10,000 (3.5) | conflicts and total merge time, as N grows |
| G2 | as G1, with slices overlapping by 1%, 10% | conflicts, and whether they are all real |
| G3 | 100,000 elements | time to load for a query; time to reflect a change to one file |
| G4 | 1,000 commits of small edits to a 100,000-element graph | repository size and `git log -p` time |

#### Which scenarios measure which criteria

| Criterion | Scenarios |
| --- | --- |
| R1 False conflicts | A1–A12, D7, D8, F1 |
| R2 Silent damage | all of A and B (clean results checked against expected), B3 above all, C1, D9, F1, F3 |
| R3 Conflict legibility | B1–B6, F2 |
| R4 Line tools | D4, D5, D6 |
| R5 Composition | D1, D8, D9 |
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
- **Generated content should be regenerated, not merged** (UC2, UC8). That argues for keeping generated and curated content in separate graphs joined by a bridge (W4, layer 5), so that a merge never has to combine the two in one line.
- **Identity decides the C series and much of B.** The phase 4 spikes should cross each layout with several identity schemes, not fix one in advance.

### 2.8 A third surface: owned graphs and proposals

*Added in phase 4, after SPIKE-013, from the project owner.*

So far the graph changes on two surfaces:
- **file-level operations**: text edited by people, scripts and agents, combined by git (W1);
- **database-level operations**: Cypher through Relate, then export (W2).

A third surface is a protocol between graphs.

- **A graph is the unit of ownership.** Each writer (a person, an agent, a generator) owns one named graph, and only it changes that graph's files. With one writer per graph, git never has to combine concurrent edits inside a graph.
- **Visibility reaches across neighbours.** A writer reads the graphs around its own, and the bridges between them, as a query sees several graphs (RFC-009 7.9).
- **Changes to a neighbour are proposals, not edits.** To change an element in a graph it does not own, a writer appends a proposal to a log it owns (an outbox), addressed to the owner. The log works like a write-ahead log: append-only, ordered, replayable. A proposal names the element, the old value and the new value. The owner applies it, rejects it, or reconciles it with other proposals.
- **Identity is a graph and a local identifier.** Local identifiers can stay readable, because uniqueness comes from the graph's name. SPIKE-013's hierarchical prefixes were an identity-level approximation of this: the prefix is a graph name flattened into the identifier, with nothing to say who may change what.

**Why the spikes point here:**
- **Shared edits still met in one file under partitioned identifiers** (SPIKE-013, I7). The partition recorded who minted an element, not who may edit it. Ownership closes that gap.
- **Union merging lacked the merge base** (SPIKE-012), so two definitions of one element could not be told apart. A proposal that carries the old value supplies the base for each property: a stale proposal is detected (compare-and-set), and a real conflict reaches the owner with both sides visible.
- **An append-only log per writer is the one shape that any git merge combines safely**, union included. SPIKE-012's hazards, spliced blocks and repeated lines, come from edits in place.

**Where it would live** is open, and both are candidates:
- **Folded into the database level.** Relate implements named graphs, ownership and an inbox of proposals; a Cypher write outside the writer's own graph becomes a proposal.
- **A framework above both levels.** A convention over the files: a folder per graph, an outbox per writer, and a check that enforces ownership by path. Tools and Relate both follow it; relate-gram or an agent harness applies proposals.

Either way, the files stay the source of truth (1.1), and a proposal is plain text that line tools can read.

*SPIKE-015 measured this (4.7).* Every mechanism worked as a convention over files plus a tool, which favours a framework above the files and Relate.

**Questions it raises:**
- **Waiting.** A change outside one's graph waits for its owner, and in a swarm the owner may be gone. Unapplied proposals could escalate to the owner of the parent graph, along the delegation tree.
- **Moving ownership.** If identity is a graph and a local identifier, moving an element to another graph changes its identity. That needs an alias record (SPIKE-013) or identifiers that do not depend on the graph.
- **Relationships across graphs** need an owner: a bridge, with its own owner (layer 5).
- **Enforcement.** git does not know about owners. A path rule, like GitHub's CODEOWNERS ("this commit touches only its writer's graphs"), can enforce ownership in the strict check or a CI gate.
- **Proposals and definitions.** The one-definition rule holds inside each graph. A proposal is not a definition; it is close to a sparse statement, and the notation should serve both. SPIKE-014 found that merging needs no sparse statements, so proposals are what would need one.
- **Phasing.** Named graphs are relate-gram's second phase, behind `RELATE_PREVIEW=ontology`, so this direction depends on work that is planned but not yet built.

**Prior art to look at:**
- ActivityPub's outbox and inbox;
- operation logs in CRDT systems;
- event sourcing's split between commands and events;
- the single-writer principle of partitioned databases;
- Uberon's temporary identifiers, rewritten at merge (3.4);
- a git pull request itself, which is a proposal outside the data.

## 3. Survey of systems that work well with git and agents

This section surveys about thirty systems that keep data in git, merge data, or coordinate many agents, and scores each on the rubric in 1.6. Its purpose is to learn from what already works and what has failed, layer by layer (1.3), before the spikes in phase 4.

### 3.1 How the survey was done

- **Six research tracks**, each covering one family of systems with the same brief:
  1. databases with their own branches and merges;
  2. text data kept in git;
  3. notes and knowledge bases;
  4. merge machinery;
  5. schema as code, and composition by overlays;
  6. the frontier of agent swarms.
- **Sources.** Each track worked from documentation, source code, papers and blog posts, with a link for every claim that is not obvious. No system was installed or tested. The full reports, with every source, are kept beside this note in [`2026-12-19-relate-gitops-survey/`](2026-12-19-relate-gitops-survey/). Claims their authors could not confirm are marked unverified there.
- **Scores are judgments, not measurements.** Each track scored its own systems, so a score of 2 in one track is not exactly a 2 in another. Where two tracks scored the same system (Quit Store was scored three times), the scores differ by at most one. Read the scores as a map of strengths, not a ranking. Phase 4 measures our own candidates.
- **Giving up hand editing scores 0.** By the rule in 1.6, a system whose data cannot be edited by hand scores 0 on every criterion, however well it merges inside its own tools. Dolt, TerminusDB, Automerge and Logseq's database version score 0 for this reason; their reports say what they do well internally.
- **The claims the conclusions rest on were checked separately** by another pass that reopened each source (3.8).

### 3.2 Scores

`–` means the criterion does not apply to that kind of system (a merge tool has no query layer, for example); `?` means it could not be judged.

| System | R1 | R2 | R3 | R4 | R5 | R6 | R7 | R8 | R9 | R10 | R11 | R12 | R13 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| **Databases with their own merges** | | | | | | | | | | | | | |
| Dolt | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| TerminusDB | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Kart (one binary file per row, in git) | 2 | 1 | 2 | 0 | 2 | 2 | 0 | 2 | 2 | 2 | 0 | 2 | 2 |
| Irmin (git-backed store, typed merges) | 2 | 1 | 2 | 2 | 2 | 2 | 2 | 1 | 1 | 2 | 1 | 2 | 1 |
| Quit Store (sorted N-Triples per graph) | 2 | 1 | 2 | 3 | 3 | 3 | 3 | 3 | 2 | 2 | 1 | 3 | 2 |
| **Text data in git** | | | | | | | | | | | | | |
| Beads (JSON Lines, before Dolt) | 1 | 1 | 2 | 3 | 2 | 3 | 1 | ? | 3 | 0 | 2 | 2 | 2 |
| sqlite-diffable, git scraping | 1 | 1 | 2 | 2 | 1 | 3 | 2 | 1 | 0 | 0 | 2 | 1 | 3 |
| JSON Lines datasets | 2 | 1 | 2 | 3 | 3 | 3 | 1 | 2 | 2 | 2 | 2 | 1 | 3 |
| Canonical RDF (sorted N-Triples) | 2 | 1 | 3 | 2 | 3 | 3 | 3 | 3 | 2 | 2 | 2 | 3 | 2 |
| OBO ontologies (ROBOT, ODK) | 1 | 2 | 2 | 1 | 1 | 1 | 2 | 2 | 2 | 1 | 1 | 3 | 2 |
| CSV with Frictionless | 2 | 1 | 2 | 2 | 2 | 2 | 2 | 2 | 1 | 2 | 3 | 2 | 3 |
| **Notes and knowledge bases** | | | | | | | | | | | | | |
| Obsidian | 2 | 1 | 2 | 2 | 2 | 2 | 3 | 1 | 1 | 2 | 2 | 1 | 2 |
| Logseq, markdown files | 1 | 0 | 1 | 1 | 1 | 2 | 2 | 1 | 1 | 1 | 1 | 1 | 2 |
| Logseq, database version | 0 | 2 | 0 | 1 | 0 | 0 | 1 | ? | 2 | 2 | 0 | 2 | 0 |
| Org-roam | 2 | 1 | 2 | 2 | 2 | 2 | 3 | 2 | 3 | 2 | 2 | 1 | 3 |
| Dendron | 1 | 1 | 2 | 2 | 2 | 2 | 2 | 2 | 2 | 2 | 1 | 1 | 3 |
| Foam | 2 | 0 | 2 | 2 | 1 | 2 | 2 | 1 | 1 | 2 | 1 | 1 | 3 |
| Open Knowledge Format | 1 | 2 | 2 | 2 | 2 | 3 | 3 | ? | 1 | 1 | – | 1 | 3 |
| Relate's markdown vault | 2 | 0 | 2 | 2 | 2 | 1 | 3 | 3 | 1 | 1 | 2 | 3 | 2 |
| **Merge machinery** | | | | | | | | | | | | | |
| git's line merge | 1 | 1 | 2 | 3 | – | – | 1 | – | 0 | 1 | – | – | 3 |
| git `merge=union` | 3 | 1 | 1 | 3 | 3 | – | – | 1 | 0 | 3 | – | – | – |
| git custom merge driver | 2 | 2 | 2 | – | – | – | – | 2 | 2 | 2 | – | – | – |
| Jujutsu | 1 | 1 | 2 | 3 | – | – | – | – | 1 | 2 | – | – | 3 |
| Pijul | 0 | 1 | 1 | 3 | – | – | – | – | 0 | 0 | – | – | ? |
| Automerge | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | – | 1 | 1 |
| Loro | 0 | 0 | 0 | 1 | 2 | 1 | 1 | 1 | 0 | 0 | – | 1 | 1 |
| Mergiraf (syntax-aware merge driver) | 2 | 2 | 2 | – | – | – | – | 1 | 1 | 2 | – | – | – |
| **Schema as code and overlays** | | | | | | | | | | | | | |
| Universal Scene Description (layers) | 3 | 1 | 1 | 1 | 3 | 2 | 3 | 2 | 2 | 3 | 3 | 3 | 2 |
| Kustomize (bases and overlays) | 3 | 2 | 2 | 1 | 2 | 3 | 3 | 2 | 2 | 2 | – | 2 | 3 |
| Atlas (schema as code) | 0 | 3 | 2 | 2 | 1 | 1 | 2 | 3 | 1 | 0 | – | – | 3 |
| Prisma Migrate | 2 | 3 | 2 | 2 | 2 | 1 | 2 | 3 | 3 | 2 | – | – | 3 |
| Terraform and OpenTofu (code) | 2 | 2 | 2 | 1 | 2 | 2 | 3 | 2 | 2 | 1 | – | 2 | 3 |
| Nix flakes (lock file) | 1 | 2 | 2 | 1 | 0 | 0 | 2 | 3 | 1 | 1 | – | – | 3 |

**What the table shows:**
- **No system scores well on R2.** Silent damage (a clean merge that gives a wrong result) is a 0 or 1 almost everywhere. The 2s and 3s belong to systems that run a check after the merge (Dolt's constraint checks, Atlas's integrity file, Prisma, OBO's ROBOT), not to systems whose merge is safe by itself.
- **R1 is only a 3 for systems that avoid merging.** `merge=union` never conflicts, and USD and Kustomize give each writer their own file and combine on read.
- **Diff locality and canonical form (R7, R8) are solved.** Several text systems score 3 on both with nothing more than a sorted, one-statement-per-line form.
- **Identity under concurrency (R9) is where most text systems are weak**, except those that mint random identifiers (Beads after its change, Org-roam) or keep a key in every record (Prisma).

### 3.3 Two natural experiments: Beads and Logseq

Two projects did what we are trying not to do: they started with text files in git as the shared form of their data and moved the truth into a database. Both stories are the clearest evidence in the survey.

**Beads** is an issue tracker built for coding agents. Its local store was SQLite, and what git carried and shared between clones was a JSON Lines file synchronized from it.
- Many agents writing at once produced merge conflicts and, by its author's account, repeated data loss.
- It first replaced sequential issue numbers with hashed identifiers so that agents could not collide.
- It then made Dolt the source of truth. The JSON Lines file is now only an export.

Two projects split off in reaction, and neither moved to a database:
- `tbd` keeps one Markdown file per issue, merges field by field, and keeps every losing value in an "attic".
- `beads_rust` stays on JSON Lines and saves a merge base.

**Logseq** is an outliner whose graph was a folder of markdown files. Its database version gives up the files as the truth. The reasons its team gave were:
- whole-file rewrites;
- identity by page title;
- a rename rewriting every file that refers to the page;
- writing an `id::` into a block whenever another block refers to it;
- indentation carrying structure;
- untyped values.

The database bought real-time sync between devices. It cost git and hand editing, and Logseq then had to add a read-only markdown mirror, with a stable identifier for each block, to win back `grep` and git.

**What both show.** Each reason these projects left text is a defect of their particular format, not of text:
- a shared file every writer touches;
- sequential or title-based identity;
- two sources of truth kept in sync;
- writes that spread beyond the element changed;
- structure that depends on position.

Each defect has a known fix (3.4). The real gain from the database was finer-grained, automatic merging, and that can be offered as optional tooling without moving the truth out of the files.

### 3.4 Lessons by layer

#### Layout

- **Adjacent insertion is the main source of false conflicts.** git reports a conflict when two branches change neighboring lines, so two additions at the same place conflict, though they are independent. Quit Store's first design, which kept sorted N-Triples, hit this, and so did OBO files sorted by sequential identifier and Beads' single file. Sorting by a random or hashed identifier scatters additions across the file, so they rarely touch.
- **There are three proven granularities, each with a cost:**
  - **One record per file** (Kart, every notes tool, `tbd`). The strongest isolation under plain git; the cost is 100,000 files at our target size, and composition becomes a union of folders rather than `cat`.
  - **One record per line** (JSON Lines, CSV, Beads). Keeps `grep`, `split` and `cat` correct for whole records; the cost is that edits to two different fields of one record conflict, because they change the same line.
  - **One statement per line** (sorted N-Triples). One-line diffs and property-level merges with plain git; the cost is that a node is spread over many lines, so `grep` and `head` no longer return whole elements.

  Gram may be able to sit between the second and third: a short line per element, with long or opaque properties on their own indented lines (1.8).
- **Nothing derived or shared belongs in the edited files.** Every such file is a guaranteed conflict:
  - Relate's `index.md`, `log.md`, id counters and digest;
  - Atlas's `atlas.sum`;
  - Dendron's `updated` timestamps;
  - Foam's regenerated link blocks;
  - Obsidian's `workspace.json`.

  Org-roam users learned to keep its cache out of git and rebuild it after each pull.
- **Structure carried by position is unsafe under line merge.** Logseq's outline used indentation for structure. Gram relationships that name both endpoints by identifier on their own line have no positional meaning.
- **Regenerate derived data rather than merge it.** This is the lock-file lesson (Nix): a generated file is acceptable in git only if a conflict in it can be fixed by generating it again.

#### Identity

- **References must use a stable identifier, and display names must be ordinary properties.**
  - Org-roam links by a random `:ID:` kept in the note, so a rename is a one-line local edit.
  - Dendron had identifiers but linked by path, and lost the benefit.
  - Obsidian, Foam, OKF and Relate's vault identify by path or title, so a rename rewrites every file that refers to the note. A reference to the old name added on another branch then merges cleanly and points nowhere.
- **Proven schemes for minting identifiers without coordination:**
  - random hashes whose length grows with the dataset (Beads);
  - ULIDs internally with short display forms (`tbd`);
  - a range per editor plus temporary identifiers rewritten at merge (Uberon, which documents this for AI agents);
  - TerminusDB's menu of key strategies: lexical, hash, value hash, random, UUIDv7.
- **Sequential identifiers are the shared auto-increment counter of databases**, which Dolt's users learn to avoid across branches. relate-gram's generated `n0…` and `r0…` are exactly this (2.1).
- **Keys derived from data merge concurrent creations silently.** Two branches that each create "Ada" get one node. Random identifiers keep them apart, and the duplicate becomes a later decision. Which is right is the open identity question; the survey shows both are used.
- **Relationships need their own identity if they carry properties.** Without it, a property change is a delete plus an add, and two parallel relationships with equal properties collapse into one. This happens in Relate's vault, which gives relationships set semantics.
- **Renames can be recorded in the data.** Terraform's `moved` blocks, kept in the edited files and chained, let a rename survive a merge with a branch that still uses the old name.

#### Merge

- **The merge unit should be the element, and the conflict unit the property.** Dolt detects conflicts per cell and TerminusDB per field. Kart and Quit Store's context merge conflict per record or node. Plain git conflicts per hunk of lines, which is neither.
- **`merge=union` plus gram's strict loader is a strong plain-git design.** Union is built into git and turned on by one versioned line in `.gitattributes`; it takes both sides' lines and never conflicts.
  - With one element per line, a real conflict (both branches set one property) becomes two definitions of one identifier. relate-gram already rejects that as a located error.
  - Every conflict is therefore still caught, at load instead of at merge, and a `relate-gram fix` step could offer to keep ours, keep theirs, or merge by property.
  - Caveats: the result needs re-sorting; a delete on one branch plus an edit on the other brings the element back; and hosted pull-request merges (the merge button on GitHub or GitLab.com) should be assumed not to apply it (3.8).
- **Custom merge drivers are optional by construction.** `.gitattributes` can name a driver, but the command it runs lives in each clone's git configuration, not in the repository, so a clone without it falls back to the normal merge. That matches "tooling as an upgrade" (G10), with two limits:
  - hosted pull-request merges do not run custom drivers;
  - Jujutsu ignores `.gitattributes`, so a gram tool would also register as a Jujutsu merge tool.
- **A semantic merge only helps if it is the merge that runs.** Irmin's typed merges and Quit Store's strategies run only inside their own tools; a plain `git merge` bypasses them. A git merge driver is how a gram-aware merge actually gets used, and it receives the correct merge base from git. TerminusDB, where the caller supplies the base, silently overwrites changes when given the wrong one.
- **A syntax-aware driver is feasible.** Mergiraf merges files using tree-sitter grammars, and tree-sitter-gram exists. Gram's top level would be an unordered set keyed by identifier, a record an unordered map keyed by property, and an array ordered and merged whole. Two snags:
  - labels would need a visible node in the grammar to merge as a set;
  - the tree-sitter versions must line up: Mergiraf uses 0.27, and this crate pins 0.25.
- **Graph validity is its own class of conflict.** No line or syntax merge knows that a relationship points at a node deleted on the other branch. The classes to report are:
  - property conflict;
  - label conflict;
  - two elements created with one identifier;
  - delete against edit;
  - dangling endpoint.

  Dolt records constraint violations after a clean merge and blocks the commit until they are fixed. For gram, the equivalent is `relate-gram check` on the merged files.
- **The schema can decide what is a real conflict.** A November 2026 paper on merging RDF with shapes flags a conflict only where a cardinality constraint would be broken: two values for a property that allows one. Everything else is a union. In one multi-agent deployment this sharply cut the decisions people had to make. It suggests that, once Relate has schemas as graphs, merge rules could come from them.
- **Never discard a losing value silently.** `tbd`'s attic and `beads_rust`'s stop-and-ask make "last writer wins" honest.
- **Conflicts can be data, not blockers.** Jujutsu lets a commit carry its conflicts so work can continue and someone resolves them later. For swarms, the Relate analogue is a load mode that sets conflicting definitions aside and reports them, instead of refusing the whole file.
- **CRDTs and patch theory give the right rules but the wrong storage.** Automerge, Loro and Pijul keep binary documents or operation logs that cannot be edited by hand. Their rules (identifiers independent of position, add-wins sets, one value per key) can be the policy inside an optional driver.

#### Workflow

- **Never keep two sources of truth in sync.** Beads' sync between SQLite and JSON Lines is what broke under many agents. Relate's database should be a disposable cache, always rebuilt from the files. This is what 1.1 already decides, and Terraform's state file (a file nobody may edit) shows the cost of the alternative.
- **Canonical form needs a command and a gate.** OBO runs a normalize step after every conflict resolution, and some RDF projects run a pre-commit reserializer. Hand edits are allowed; the tool restores the canonical form. relate-gram's `normalize` and `check` already fill both roles.
- **A semantic diff is the cheapest upgrade.** A `relate-gram diff` usable as git's external diff would show which elements and properties changed, without changing the format.

#### Composition

The composition systems in the survey (USD, Kustomize) combine layers into **one view by precedence**. That is the inline model of layer 5, not the separate graphs and bridges that relate-gram plans. Their lessons are worth keeping, but only some of them carry over.

**What these systems do.**
- **Composition can replace merging.** USD and Kustomize avoid most text merges by giving each writer its own file and combining on read. Adding a writer means adding a file, so git never sees two writers on one line. Quit Store keeps one file per named graph for the same reason. Of everything in the survey, this pattern scales best with the number of agents.
- **USD's rules in brief:**
  - A root layer lists its sublayers, strongest first.
  - Each layer holds sparse opinions about elements, named by path.
  - Each property resolves on its own: the strongest opinion wins, so layers that set different properties of one element never conflict.
  - A block removes a weaker layer's value.
  - Lists compose with prepend, append, delete and reset.
  - Deletion is a tombstone (`active = false`) that a stronger layer can undo.
  - `def` defines an element and `over` only overrides one, so an `over` with no `def` anywhere stays invisible. A typo does not create a new element.
- **What they lack:** USD never reports a conflict. The stronger layer wins silently, and a relationship to a missing element composes without error.

**What carries over to separate graphs and bridges:**
- **One writer per file, or per graph.** This is what removes conflicts, and it holds equally when the parts stay separate graphs.
- **Deletions as tombstones.** USD's `active = false` and Kustomize's `$patch: delete` are additions, so they merge like any other line. Inside one graph this is the answer to union merging bringing a deleted element back (3.7).
- **Describe state, not history.** Prisma moved from an ordered log of migrations, which breaks under branching, to a graph keyed by content hashes. Gram files should describe each graph as it is, not as a list of operations.
- **Keyed collections, not positional ones.** Kustomize's strategic merge and USD's list operations match items by identity, never by position.

**What does not carry over:** precedence order, `over`, blocks and the report of contested values. They exist only because several files describe one element in one view. Separate graphs keep each element in one graph, and a bridge relates elements instead of combining them. They would matter again only if inline overrides were ever wanted, and then the one-definition rule (ADR-001, ADR-004) would have to tell definitions from overrides.

**What the survey did not cover.** Prior art for separate graphs joined by bridges was not surveyed:
- Linked Data link sets: VoID linksets, and `owl:sameAs` between datasets;
- Neo4j's composite databases (Fabric);
- queries over several graphs in GQL.

They are worth a short follow-up before the bridge spikes.

### 3.5 Agent swarms: how many is "many"

**Largest documented numbers on one shared artifact, as of December 2026** (details and sources in the swarm report):
- **Hundreds at once on one codebase:** Cursor's long-running agents; Amazon's AWS emulator; the port of Bun from Zig to Rust with Claude Code workflows.
- **About 1,000:** a Microsoft research system ran up to 1,024 agents in one shared workspace with no central coordinator, and Anthropic reported a team of 1,000 agents on one project.
- **Much smaller for typical use:** Anthropic's C compiler was built by 16 agents, and Claude Code's default limit on subagents at once rose from 20 to 64 only this month.

**The trend:** the most agents on one artifact went from about ten in 2025 to about a thousand in 2026; a typical setup from one to five to about ten to twenty.

**N for scenario G1 (and R10):**

| Value | N | Elements per agent at 100,000 | Why |
| --- | --- | --- | --- |
| Today | 32 | about 3,000 | within what people run now with plain git |
| Frontier | 1,000 | about 100 | documented today; locks and a central integrator are known to fail here |
| Stress | 10,000 | about 10 | about a year out by the trend; each agent effectively owns single elements |

**How swarms divide and combine work:**
- **As a tree.** Planners hand scopes to sub-planners and workers, so combining should also work as a tree: merges must give the same result in any order and grouping.
- **No locks and no shared index file.** With a shared lock file, 20 agents at Cursor achieved the throughput of two or three. A claim on work, if needed, should be one file per claim.
- **One branch per agent.** A merge should touch only what that agent changed. Any file every agent touches (an index, a counter, a header with a digest or a count) becomes the hotspot.
- **Many conflicts are structural.** A July 2026 study of agents' pull requests found that about 42% of conflicts were add/add or modify/delete. In a graph those are duplicate nodes and dangling references, which git merges cleanly. A check after every merge is the minimum.
- **More agents give diminishing returns.** Anthropic measured software teams speeding up only 1.3 to 1.6 times per doubling. The frontier and stress values test the format's limits; they are not a promise of throughput.

### 3.6 What the survey suggests for gram

These are hypotheses for phase 4, not decisions.

1. **One element per line, sorted by an identifier that scatters.** Sorting by identifier places each element independently of creation order, and identifiers that are random or hashed spread additions across the file. That removes the append hotspot of 2.1. Long or opaque properties go on their own indented lines.
2. **Plain git with `merge=union`, plus `relate-gram check` after every merge.** Real conflicts show up as located duplicate definitions, and graph damage (dangling endpoints, delete against edit) as check errors. A hook or a CI step runs the check; neither is needed for the merge to happen.
3. **Identifiers that cannot collide for anything created concurrently.** Retire sequential generated identifiers, or give them a writer prefix, and compare random, hashed and key-based identity in the spikes.
4. **A gram merge driver as the upgrade.** It would merge by element and property, never discard a losing value silently, and report the graph conflict classes. It could be built on Mergiraf or on relate-gram's own reader.
5. **Separate graphs and bridges for many writers.** One graph, with its own files, per agent, source or generator, each following the one-definition rule; bridges for the relationships between them; tombstones for deletion inside a graph; and a check that finds bridge endpoints their graph no longer has.
6. **Nothing derived in the edited files.** No index, counters, digests or embeddings computed from the data. The database and any caches are rebuilt from the files.
7. **A semantic `relate-gram diff`** for review.

**Requests for Relate that the survey raises:**
- The vault turns a dangling link into a stub node, which can bring back a node another branch deleted. A dangling reference should be an error or a visible state.
- The vault keeps id counters and a digest beside the data.
- Relationships have no identity of their own.

### 3.7 Tensions the survey exposes

- **One element per line against property-level merging.** Plain git can only merge per line. Either an element is one line and two edits to one element conflict (or, under union, become duplicate definitions), or an element spans lines and `grep` stops returning whole elements. The spikes should measure both, and a middle form.
- **The one-definition rule against union merging.** relate-gram treats a second definition of an element as an error (ADR-001, raised into the constitution by ADR-004). Under `merge=union`, two branches that edit one element leave two definitions of it. That makes the rule a safe conflict detector, but too strict a one:
  - **Each definition is a full snapshot.** A branch that changed only `city` still restates the old `role`, so edits to different properties of one element (scenario A2) also fail to load.
  - **After the merge, nothing shows which side changed what.** Only the merge base can tell a real conflict from a restated old value. A `relate-gram fix` run afterwards would have to fetch the base from git; a merge driver is given it.
  - **Relaxing the rule does not help.** "A second definition is fine if it agrees" never applies, because two full snapshots disagree on whatever changed.
  - **Deletion is not covered.** A deleted element that the other branch edited comes back as one definition, which the rule cannot catch; that needs a tombstone or the base.

  Two ways out, to spike:
  - Keep full definitions and the rule, and do property-level merging in a driver that has the base.
  - Add sparse statements beside the one full definition.

  Separate graphs do not meet this rule at all: each graph has its own definitions.

  *SPIKE-012 measured this (4.4).* With tombstones, the rule and union work together: union never stops, and the rule reports the second definition. Combining agreeing definitions gained one scenario and, without tombstones, brought back a deleted node.
- **Separate graphs against reading the whole.** Each graph is simple on its own: its files can be read, searched with `grep` and checked alone. But the dataset is the graphs plus their bridges. A reader who wants the whole must load several graphs and follow the bridges, and a bridge can only be checked together with the graphs it joins.
- **Random identifiers against readable ones.** Identifiers that scatter and never collide are opaque, while readable identifiers (`ada`) cluster and can collide. Org-roam and `tbd` show one answer: a stable random identifier for references, and a readable name as a property or a short display form.

### 3.8 Claims checked

A separate pass reopened the sources of the claims this section relies on, on 19 December 2026. None was found to be invented or contradicted. The corrections are already applied above.

| Claim | Result |
| --- | --- |
| Beads made Dolt its source of truth, and its JSON Lines file is now an export | Confirmed (move in mid-February 2026). Correction: before the move, SQLite was the local store and the JSON Lines file was synchronized from it into git. |
| Logseq's database version keeps data in SQLite, with an optional markdown mirror that carries a stable identifier per block | Confirmed. The mirror is one-way for now; two-way sync is announced, not shipped. |
| Quit Store keeps each graph as a sorted file in git, with "three-way" and "context" merge strategies | Partly: since late 2018 each graph is a sorted N-Triples file plus a small file holding the graph's name (earlier versions used N-Quads). The strategy names come from its source code, not its documentation. |
| A Microsoft research system ran up to 1,024 agents with no central coordinator | Confirmed (September 2026). Correction: the agents share a Gitea workspace; the paper does not say "one repository". |
| Anthropic reported a team of 1,000 agents | Confirmed (15 December 2026). |
| GitHub tested 5,000 concurrent agents on one repository | Confirmed as an internal test reported on 5 November 2026. |
| At Cursor, 20 agents sharing locks had the throughput of two or three | Confirmed (14 January 2026); Cursor moved to optimistic concurrency. |
| A paper on merging RDF with shapes flags conflicts only where cardinality is bounded | Confirmed (November 2026, one author, results from one deployment). |
| Uberon uses temporary identifiers intended for AI agents, replaced at merge, and a range per editor | Confirmed. |
| `merge=union` takes lines from both sides without conflict markers | Confirmed; git's documentation also warns that the order of the result is not defined, so it must be re-sorted. |
| Hosted pull-request merges apply `merge=union` or custom drivers | No GitHub documentation. A long-standing community request relays a 2017 support reply that GitHub ignores user-defined `.gitattributes` merge settings. GitLab.com likewise runs no custom drivers; a self-managed GitLab can. Treat hosted merges as plain line merges. |
| Mergiraf adds languages through tree-sitter grammars, on tree-sitter 0.27 | Confirmed for its main branch; this crate pins tree-sitter 0.25. |
| Claude Code's default limit on subagents at once went from 20 to 64 | Confirmed in its changelog. |

## 4. Spikes

Each spike is its own `design/spikes/SPIKE-NNN-*/SPIKE.md`. Its parent is RFC-009 (`design/rfc/RFC-009-graphs-in-git.md`), which holds the problem and goals of section 1 and is where the spikes' findings will be cited. Every spike reuses SPIKE-010's harness, so its results compare directly with the baseline.

### 4.1 Sequence

| Spike | Question | Status |
| --- | --- | --- |
| [SPIKE-010](../spikes/SPIKE-010-merge-baseline/SPIKE.md) | How do today's text forms merge under plain git? (baseline) | done |
| [SPIKE-011](../spikes/SPIKE-011-gram-layouts/SPIKE.md) | gram layouts: elements separated by a blank line, one property per line, one file per element or per node; placement by readable against scattered identifiers | done |
| [SPIKE-012](../spikes/SPIKE-012-union-merge/SPIKE.md) | `merge=union` and a strict `relate-gram check` after every merge; tombstones for deletion | done |
| [SPIKE-013](../spikes/SPIKE-013-identity-schemes/SPIKE.md) | Identity schemes under concurrency: written, key property, content hash, random, writer-prefixed, hierarchical prefixes; renames; nested splits | done |
| [SPIKE-014](../spikes/SPIKE-014-merge-driver/SPIKE.md) | A gram-aware git merge driver with the merge base, as the optional upgrade | done |
| [SPIKE-015](../spikes/SPIKE-015-owned-graphs/SPIKE.md) | Separate graphs joined by bridges; owned graphs with proposal logs (2.8); annotations inline against an annotation graph; a short survey of prior art for bridges and proposals first | done |
| [SPIKE-016](../spikes/SPIKE-016-opaque-values/SPIKE.md) | Opaque values: inline vectors under a line-width limit, against vectors beside the files | done |
| [SPIKE-017](../spikes/SPIKE-017-query-from-files/SPIKE.md) | Relate querying gram files directly through Relate 1.7's folder codec (goal G8, R11) | done |
| [SPIKE-018](../spikes/SPIKE-018-scale-and-swarms/SPIKE.md) | Scale and swarms: scenario series G at N = 32, 1,000 and 10,000; size in git | done |
| [SPIKE-019](../spikes/SPIKE-019-prefix-partitions/SPIKE.md) | Prefix partitions: files by identifier prefix at two granularities, one element or one property per line (from 5.4) | done |

SPIKE-011 to SPIKE-014 build on each other, in that order. SPIKE-015, 016 and 017 are independent of them and of each other. SPIKE-018 runs last, on the candidates that survive. SPIKE-019 answers the choice the first draft of section 5 left open.

**SPIKE-015's scope.** Graphs, bridges and ownership are one spike, because ownership is what a graph adds over a partition. It compares three ways for several writers to share a dataset:
- one shared graph in element files (SPIKE-012's best);
- one graph with partitioned identifiers and partition files (SPIKE-013);
- owned graphs with bridges and proposal logs (2.8).

Scenarios, beyond series A to C and D9 (a bridge endpoint deleted):

| Scenario | What happens |
| --- | --- |
| P1 | two writers change one element that neither owns, through proposals |
| P2 | two proposals set one property to different values |
| P3 | a proposal whose old value is out of date |
| P4 | a writer proposes a change, and the owner is gone |
| P5 | an element moves to another owner while others refer to it |
| P6 | a relationship between elements of two graphs, created by a third writer |
| P7 | a commit that changes a graph its writer does not own |

Measures:
- git conflicts (owned graphs should have none);
- how legibly each conflict reaches its owner;
- how many steps and commits one change to a neighbour takes;
- how readable local identifiers are;
- whether a path-based check enforces ownership.

The spike should also say which candidate home in 2.8 each mechanism needs, the database or a framework above it.

### 4.2 Baseline (SPIKE-010)

Twenty-four scenarios (series A, B and C of 2.6) were run with plain `git merge` on seven formats:
- three ways of writing gram: hand edits appending new elements, hand edits inserting them in identifier order, and relate-gram's export;
- Relate's JSON store;
- the markdown vault as committed, without its hidden folder, and without that folder and its two derived views.

**Independent edits that merged cleanly**, out of 16 scenarios that expect a clean merge:

| Format | Merged cleanly |
| --- | --- |
| Relate's JSON store | 1 |
| The markdown vault as committed | 0 |
| The vault without its hidden folder | 3 |
| The vault without its hidden folder, `index.md` and `log.md` | 11 |
| gram, by export or by appending hand edits | 3 |
| gram, hand edits in identifier order | 6 |

**What it showed:**
- **The JSON store is one line.** It conflicts on every change, so it never merges wrongly, but every conflict is the whole graph.
- **The vault conflicts in its derived files and engine state, not in its notes.** Every merge conflicted in `.relate/manifest.json`, and most also in `log.md`. Opening it and saving with no change rewrote 82 lines. Without them, one file per node with one property per line merged almost everything.
- **git conflicts on adjacent lines.** With one gram element per line, two changes to neighboring elements conflict, as do two changes to one element. Inserting in identifier order fixes bulk and anonymous additions, but readable identifiers that sort together still collide.
- **A deleted node comes back silently, in gram and in the vault.** One branch deletes a node, the other adds a relationship to it, and the merge is clean. gram loads a placeholder node, and `relate-gram check` only warns; the vault creates a stub.
- **A vault without its hidden folder opens empty.** When the folder is left out of git and the codec is not named, Relate reads the vault as an empty database and writes a JSON store into it.

The spike's section 5 has the full results and the baseline scores.

### 4.3 Layouts (SPIKE-011)

The same 24 scenarios were run on fourteen gram layouts. A layout is a choice of one element or one property per line, the order of elements, blank lines, and how elements are spread over files. Every layout loads by joining its files with `cat`.

**Independent edits that merged cleanly**, out of 16:

| Layout | Merged cleanly |
| --- | --- |
| One element per line, one file, by identifier | 5 |
| The same with a blank line between elements | 6 |
| One property per line, one file, keys in the order set | 9 |
| One property per line, sorted keys, a blank line between properties | 11 |
| One element per line, one file per element | 11 |
| One file per element, one property per line, sorted keys | 15 |

**What it showed:**
- **False conflicts come in three groups, and each layout choice removes one.**
  - Two edits to one element: property lines and sorted keys remove most of these.
  - Edits to neighbouring elements: property lines or separate files remove these.
  - Two insertions at one point: only one file per element removes these, because a new element is a new file.
- **Line tools see elements only when an element is one line.** With property lines, `grep` returns fragments and `split` cuts elements. With one file per element, the file is the element, so `ls`, `cat`, `rm`, `mv` and `grep -l` work on whole elements.
- **No layout detects a deletion against a new reference (B3) or fixes a rename against the old name (C3).** Grouping relationships with their source caught both in this graph by accident of sort order.
- **Hash order gains nothing**, and gram's missing trailing comma made no measured difference (by inspection it costs one case and one line per append).

This answers RFC-009 open question 7.6. One file cannot have both line tools and property-level merging. A folder of element files can, so it becomes a candidate *merge form* beside a one-element-per-line *stream form*. They are the same notation, joined by `cat` and split by a tool. The full results, and the costs not measured (file count at 100k, file names on case-insensitive file systems, names for anonymous relationships), are in the spike.

### 4.4 Union merging, a strict check and tombstones (SPIKE-012)

Four layouts from SPIKE-011 were merged with git's default and with `*.gram merge=union`, with and without tombstones (a line left in place of a deleted element). Each result was read three ways:
- today's loader;
- a strict check in which a node referenced but never defined is an error;
- the strict check, but combining two definitions of one element when they don't contradict.

**Selected rows**, with the strict check. Clean and correct is out of 16 scenarios; caught is out of 7 real conflicts:

| Configuration | Clean and correct | Stopped by git | Failed the check | Caught | Silent damage |
| --- | --- | --- | --- | --- | --- |
| One element per line, today's loader | 5 | 11 | 0 | 6 | B3, C3 |
| One element per line | 5 | 11 | 0 | 7 | – |
| … with union | 9 | 0 | 6 | 5 | B2, C2, C5 |
| … with union and tombstones | 9 | 0 | 7 | 7 | – |
| One file per element, one property per line, tombstones for deletions | 15 | 1 | 0 | 6 | B5 |

**What it showed:**
- **The strict check removes all silent damage that plain git leaves**, in every layout, except the debatable B5. It is today's check with one warning raised to an error.
- **Union turns every git conflict into a clean merge or a failed check.** In one file with one element per line, clean merges go from 5 to 9: insertions at one point are kept side by side, and two edits to one element become two definitions, which the check reports.
- **Without tombstones, union brings deleted elements back silently.** Tombstones close that, and are needed only where union is used.
- **Union splices multi-line blocks** that share lines such as `})`. Here that gave syntax errors; it is only safe with one element per line or per file.
- **Combining definitions gained one scenario.** Without tombstones it also brought back a deleted node. Two full definitions disagree on whatever either side changed; only the merge base can separate them.
- **Tombstones for renames hide renames from git.** With one file per element and one property per line, git's rename detection carried an edit to a renamed node's new file (C2). A tombstone left at the old name prevented that.
- **Under union the merge always commits**, so the check must run as a gate, and hosted merges that ignore `.gitattributes` get plain merges.

This answers RFC-009 open question 7.7: the one-definition rule stays. The spike has the full matrix of twenty configurations.

### 4.5 Identity schemes (SPIKE-013)

Nine concurrent-creation, rename and nested-split scenarios were written once over harness handles. Each identity scheme turned the handles into gram identifiers on the branch that created them. The results were compared by meaning, not by identifier, under SPIKE-012's three best setups, all with the strict check.

**Merged right, out of 9** (the last column is one file per partition of the identifier space, with property lines, for the prefix schemes only):

| Scheme | Example | One file per element | One file, plain git | One file, union | One file per partition |
| --- | --- | --- | --- | --- | --- |
| Sequential (export today) | `n0`, `r0` | 4 | 3 | 3 | – |
| Written, readable | `ada` | 7 | 3 | 5 | – |
| Key from the name | `ada` | 5 | 3 | 4 | – |
| … with an alias left on rename | `ada` → `lovelace` | 6 | 4 | 5 | – |
| Hash of creation content | `haf296045156e` | 9 | 5 | 5 | – |
| Random | `x8158c6f59b8c` | 9 | 2 | 5 | – |
| Time-ordered (ULID-like) | `u00000152a80b` | 9 | 1 | 6 | – |
| Writer-prefixed, central allocator | `a1`, `c1` | 9 | 0 | 5 | 9 |
| Writer-prefixed, letters chosen locally | `a1`, `c1` | 8 | 0 | 5 | 8 |
| Hierarchical prefix | `p1_2_7` | 9 | 1 | 6 | 9 |

**What it showed:**
- **With one file per element, any identifier minted without coordination merges every concurrent creation.** In one file, the identifier also decides where new elements land. Time-ordered and writer-prefixed identifiers make both branches insert at the same point, so they did worst there.
- **Sequential identifiers collide on every concurrent creation**, loudly.
- **Identifiers derived from data treat equal data as one element.** Two branches creating the same person merge into one. Homonyms and parallel relationships collide, loudly.
- **Renaming through the identifier breaks references made on another branch.** The strict check catches it. An alias record (`(ada:Moved {to: lovelace})`) repairs it, at the cost of git's rename detection. A name kept as a property costs nothing.
- **Anonymous relationships are a hazard.** Union can repeat unchanged lines when two changes are close (git joins nearby conflict regions). An identifier makes the repeat a reported second definition; an anonymous relationship is silently doubled.
- **Hierarchical prefixes partition the identifier space without coordination.** A writer delegates prefixes under its own (`p1_1`, `p1_2`), as H3 cells or CIDR blocks nest. In a nested split (two writers, two sub-agents each), flat prefixes collided when the subtrees met unless a central allocator handed them out; hierarchical ones did not.
- **One file per partition is a third layout.** Each writer only adds to its own files. The nested split left 5 files instead of 37, and merged cleanly. Edits to shared elements still meet in one file, so property lines are needed there. The partition records who minted an element, not who owns it.
- **Readability is the cost.** Minted identifiers are 13 characters nobody can read or type from memory. A mixed policy fits: readable identifiers where people write, minted ones where tools and agents create in bulk, the strict check for any collision.

### 4.6 A merge driver (SPIKE-014)

A git merge driver is a program git runs to merge one kind of file, given the merge base and both sides. `.gitattributes` names it; each clone's git configuration supplies the command, so a clone without it gets the ordinary line merge. The spike wrote one in Python on a gram reader. It merges by element and by property with the base, writes the result in canonical layout, and writes each conflict as the conflicting element in git's markers after a comment naming the field and its three values. It was run on series A to C, on a new false-rename scenario R1, and on SPIKE-013's identity series, all with the strict check.

**Selected rows.** Clean and correct is out of 16; caught is out of 8 real conflicts (B1–B6, C5, R1):

| Configuration | Clean and correct | Caught | Silent damage |
| --- | --- | --- | --- |
| One element per line, plain git | 5 | 8 | – |
| … with the driver | 15 | 7 | B5 |
| … with the driver and exact rename detection | 16 | 7 | B5 |
| … with the driver and rename detection by similarity | 16 | 6 | B5, R1 |
| One property per line, sorted keys, driver and exact renames | 16 | 7 | B5 |
| One file per element, property lines, plain git | 15 | 7 | B5 |
| … with the driver and exact renames | 16 | 7 | B5 |

**What it showed:**
- **Every independent edit merges, in every layout.** One file with one element per line goes from 5 to 16.
- **With unique minted identifiers, one file merges every concurrent creation** (9 of 9 for random and hierarchical identifiers, against 2 and 1 under plain git). The driver merges by identifier and then sorts, so insertions no longer compete for a place.
- **Inside one file, the driver catches a deleted node's new relationship (B3) and a reference to a renamed node's old name (C3).** Across element files it cannot, because it sees one file at a time; the strict check still does.
- **Rename detection is needed, and only exact detection is safe.** Without it, the driver loses a renamed-and-edited node that git's own file rename detection merged (C2). Detection by similarity took a new, different element for a renamed one and moved the other branch's edit onto it, silently (R1).
- **Conflicts name the field, but are larger** (40 lines against 18 in the property layout), because both sides show the whole element, and they sit after the merged elements rather than in place.
- **It costs little and fails safe.** 1.25 s for a 100,000-element file in Python; an unreadable side falls back to git's line merge.
- **Not every merge runs it.** Hosted pull-request merges and jj ignore custom drivers, and tree conflicts (a file deleted on one side and changed on the other) never reach one. The plain-git result is the floor, and the strict check stays the safety net.

This answers the tension in 3.7 and RFC-009 open questions 7.6 and 7.7 together: full definitions, the one-definition rule and a driver with the base merge by property. Sparse statements are not needed for merging, only perhaps for proposals (SPIKE-015). A single stream file is viable where the driver runs; the layout chosen should still merge well where it does not.

### 4.7 Owned graphs and proposals (SPIKE-015)

A short survey of prior art came first (twelve systems, from Linked Data linksets and Neo4j composite databases to OpenStreetMap's versions and CODEOWNERS). Then the spike tested 2.8 as a convention over files:
- **One file per graph.** Each graph is one file, `graphs/<g>.gram`, with one element per line.
- **Qualified identifiers.** Every identifier is qualified by its graph (`people.ada`, which gram accepts as a plain symbol), so `cat graphs/*.gram` is the whole dataset and the strict check sees references across graphs.
- **One writer per file**, named in an `OWNERS` file with a parent who may act for an absent owner.
- **Proposals.** A writer creates in its own graph, and proposes any other change as a gram subject pattern in its own outbox:
  ```
  [b.p1:Proposal {to: hr, op: set, key: role, old: engineer, new: manager} | people.ada]
  ```
- **Replies.** Owners apply proposals by compare-and-set, and answer in their own outboxes:
  ```
  [hr.r2:Reply {status: conflict, reason: "role: base engineer, now lead, proposed manager"} | b.p1]
  ```

Series A to C were run with two ownership assignments (neither writer owns the shared data; one writer owns it all). Each ran with three ways of comparing: by property, by the element's version, and hybrid (by property for nodes, by version for relationships). Separate runs covered an absent owner, an element changing owner, a commit to another's graph, and an annotation graph.

**Selected rows.** Clean and correct is out of 16; caught is out of 6 (B4 cannot occur, because identifiers carry their graph):

| Setup | Clean and correct | Caught | Silent damage | False conflicts |
| --- | --- | --- | --- | --- |
| One shared graph in element files, strict check (SPIKE-012) | 15 | 6 of 7 | B5 | 1 |
| … with the merge driver (SPIKE-014) | 16 | 6 of 7 | B5 | – |
| Owned graphs, compare by property | 16 | 5 | B5 | – |
| **Owned graphs, hybrid** | **16** | **6** | – | – |
| Owned graphs, compare by element version | 11 | 6 | – | 5 |

**What it showed:**
- **No git conflict in any run.** Every file has one writer and outboxes only grow, so plain git, hosted merges and jj all give the same result.
- **Hybrid compare-and-set is the first setup in the spikes with no false conflict and no silent damage.** A node is compared property by property. A relationship is compared as one versioned value, so a changed type against a new property (B5) is reported.
- **Conflicts reach the owner with the base, current and proposed values**, one proposal at a time.
- **The strict check still matters across graphs.** A node deleted by its owner while another writer adds a relationship to it (B3, D9) passed every owner and failed the check as a dangling reference. Ownership does not replace the check.
- **Changes that span owners pass through broken states.** A deletion whose relationships live in another owner's bridge failed the check between the two owners' commits. So did an element handed to a new owner, until the new owner created it.
- **Owners must be present.** An absent owner's proposals stayed pending until escalation let the parent apply them a round later.
- **An element can change owner** with an alias at the old identifier and a `create` proposal. A proposal sent to the old owner was forwarded, and references followed the alias.
- **Ownership is enforceable by path.** A commit touching another writer's graph failed a check of authors against `OWNERS`.
- **Annotations fit as a graph of their own.** They need no proposal, and the check reports them as orphans when their target is deleted. Inline annotations would each be a proposal to the annotated graph's owner.
- **The cost is steps.** Each change to a neighbour takes a proposal, a merge and an owner's commit: 33 proposals and 20 owner commits for 24 scenarios when neither writer owned the shared data.

**What the survey added:**
- **Relationships across graphs are usually forbidden.** Neo4j composite databases and SQL/PGQ forbid them, and use proxy nodes or a linking graph instead, so a bridge graph is the common answer.
- **Broken links are found after the fact.** OpenStreetMap alone refuses to delete what is still referenced.
- **Compare-and-set on a version is common** (OpenStreetMap, EventStoreDB).
- **Ownership is enforced outside the data.** CODEOWNERS fails open when an owner does not exist.

This answers 2.8's question of where the mechanism lives: nothing needed the database. That favours a framework above the files and Relate, with relate-gram applying proposals. It also qualifies RFC-009 7.9:
- **Owned graphs suit** generated and partitioned data (W4, W5).
- **One shared graph** with the strict check, or the driver, remains the better fit where many writers edit the same elements (W1).

### 4.8 Opaque values (SPIKE-016)

The spike ran series F, plus two scenarios, on 1,000 documents with 384-dimension vectors. The vectors came from a simulated model, so freshness could be checked exactly. It compared seven layouts:
- one element per line, with and without provenance (the model and a hash of the source text);
- the same with SPIKE-014's merge driver;
- a line-width limit of 100, which puts the vector on a line of its own;
- one file per element, with a blank line between properties;
- vectors as a graph of their own;
- no vectors in git at all: a one-line declaration of the source property and the model, and a cache keyed by model and source text.

**Selected rows:**

| Layout | Re-embed against 10 hand edits (F1) | Two re-embeddings (F2) | One hand edit (F3) | Re-embed against 10 new documents (F4) | Pack after base, then after one re-embedding |
| --- | --- | --- | --- | --- | --- |
| One element per line | conflict, 2,000 lines | conflict, 2,000 lines | stale, detected | conflict | 1.58 MB, then 3.17 MB |
| … without provenance | conflict | conflict | **stale, silent** | conflict | the same |
| … with the merge driver | clean, 10 stale detected | conflict, 2,000 lines | stale, detected | clean, 10 of another model detected | the same |
| A line-width limit | conflict, 58 lines | conflict, 8,704 lines | stale, detected | conflict | the same |
| One file per element | clean, 10 stale detected | conflict, 1,000 files | stale, detected | clean, 10 of another model detected | 1.83 MB, then 5.49 MB |
| Vectors in a graph of their own | clean, 10 stale detected | conflict, 2,000 lines | stale, detected | conflict | 1.57 MB, then 3.13 MB |
| **Declared index and a cache** | **clean, all fresh** | **conflict, 2 lines: the model** | **fresh** | **clean, all fresh** | **0.02 MB, then 0.02 MB** |

**What it showed:**
- **The files are almost all vector.** Vectors were 92 to 95% of the bytes, and 98% at 1,536 dimensions. git compressed them only to 68%, and each re-embedding added the whole set again: about 158 MB per re-embedding at 100,000 elements and 384 dimensions, 620 MB at 1,536.
- **In one file, a re-embedding conflicts with every other change.** A line-width limit did not fix it: the provenance on the readable line changes with each re-embedding, next to the text.
- **Keeping the vector off the readable line removes the false conflicts.** A file per element with blank lines, a vector graph, or the merge driver all merged independent edits.
- **Provenance is what makes those clean merges safe.** It reported every vector left stale by a hand edit, and every vector of the wrong model. Without it, a hand edit left a silently stale vector.
- **Line tools suffer.** Ten one-word edits made a 185 KB diff in the line layout (3 KB with one file per element). A three-letter token found in no text still matched 5 lines inside vectors at 384 dimensions, 20 at 1,536.
- **gram's vectors are byte-stable**, so the exact-text concern of 1.8 does not arise.
- **A declared index with a cache was the only layout with no false conflict and no stale vector.** Its one conflict was the choice of model, in two lines. It keeps the repository at the size of the text. Its cost is recomputation (every vector on a model change or in a fresh clone), which is model time and was not measured.

This bears out the project owner's view in 1.8. Embeddings computed from an element's own properties belong in a declared index, not in the files. Vectors that are the only copy of their information can stay in the files, off the readable line and with provenance. For the formatter, a line-width rule is unnecessary: no width holds a vector. What matters is opaque values last, on their own line.

### 4.9 Querying the files (SPIKE-017)

Relate 1.7 makes its *folder codec* interface public: a plug-in that turns a folder of files into a graph when Relate opens the folder, and writes the graph back at a checkpoint. The spike wrote a minimal gram codec (about 300 lines) and timed it on 100,000 elements (50,000 nodes, 50,000 relationships, 6.1 MB), in three layouts, inside git repositories. Baselines: `relate_gram::load` into an in-memory database on every invocation, and Relate's own store.

| Layout | Open | Open after an outside edit | Checkpoint after a one-property Cypher edit | Diff |
| --- | --- | --- | --- | --- |
| One file | 1.23 s | 1.25 s | 0.33 s | +1 −1 |
| 64 partition files | 1.24 s | 1.27 s | 0.33 s | +1 −1 |
| One file per element | 3.23 s | 3.41 s | 2.81 s | +1 −1 |
| `relate_gram::load` into memory | 2.42 s | the same | — | — |
| Relate's own store | 0.19 s | — | — | — |

**What it showed:**
- **Relate queried the files with no import step.** Queries then ran as fast as from Relate's own store (9 ms for a two-hop expansion by an unindexed property).
- **Every open reads every file**, with or without the sidecar, so a change to one file costs a full open. Outside edits, a plain git merge and a fresh clone with no sidecar were all read correctly at the next open.
- **Reading gram is three quarters of an open** (0.92 of 1.23 s, about 9 µs per element). Reading the 64 partition files one per thread took 0.10 s instead.
- **One file per element is the slow layout for querying**: 2 s more per open, about 2.5 s more per checkpoint, and a sidecar four times larger. Partition files cost nothing over one file.
- **A Cypher edit came back as a diff the size of the edit**, and a checkpoint with no change left canonical files byte for byte. But the codec writes the whole graph at every checkpoint, so a valid line that is not canonical is rewritten by the next one, and lands in an unrelated edit's diff.
- **Elements created through Cypher need identity from the codec.** The spike's codec named new nodes from Relate's internal ids, which two clones allocate alike, and wrote new relationships without identifiers: the collisions SPIKE-013 measured.
- **Relate leaves `.relate/`, `.relate.lock` and `.relate.writer` beside the files**, and once failed transiently with `No such file or directory`, naming no path, right after a `git commit`.

Scores: R11 2 (no import step, 1.2 s per open, no reload of one file); R8 2 (byte-stable only while the files are canonical).

A gram folder codec meets G8 at the target size. It would be faster by reading partition files in parallel, and Relate could make a one-file change cheap by decoding only the files whose recorded stats changed. The codec owns the canonical form and the identity of new elements, so it should keep the text of unchanged elements and mint unique keys.

### 4.10 Scale and swarms (SPIKE-018)

Simulated agents (random edits from a fixed seed, one commit per agent on its own branch) changed slices of a graph of 100,000 elements. git merged their branches with no checkout (`git merge-tree`), one after another and as a tree, for N = 2, 32, 1,000 and 10,000. Five layouts were tried: one file, 256 partition files, one file per element, and the first two again with SPIKE-014's merge driver. Slices were contiguous (handed out by identifier range) or scattered, and overlapped by 0, 1 or 10% for series G2.

Merges that conflicted out of all merges, one after another; every one of these conflicts was false:

| Layout | Slices | N = 32 | N = 1,000 | N = 10,000 |
| --- | --- | --- | --- | --- |
| One file, or partition files | contiguous | 0/31 | 5 to 7/999 | 227/9,999 |
| One file, or partition files | scattered | 29/31 | 257/999 | about 1,050/9,999 |
| Either, with the driver | both | 0/31 | 0/999 | not run |
| One file per element | both | 0/31 | 0/999 | 0/9,999 |

**What it showed:**
- **Every merged graph was right, and every real conflict was caught**, in every layout and at every N (1,026 of 1,026 at N = 10,000 with 10% overlap).
- **Element files never conflicted falsely, and the driver removed every false conflict.** Files with one element per line conflicted on adjacent lines at slice boundaries, and on scattered work at every N. Partition files did no better than one file on scattered work.
- **10,000 branches merged in about 12 minutes as a tree** in partition or element files, about 65 ms a merge. Merging as a tree gathers false conflicts into fewer merges; it does not remove them.
- **One file costs 6 MB per branch and per merge.** The same merges took 41 minutes and left 12.5 GB of loose objects before packing. `git log -p` over 1,000 commits, or one element's history, took 16 s (0.05 s for one element's history in partition files). The Python driver took 2.4 s a merge on one file; on partition files it cost about 100 ms over plain git when each branch edited one contiguous slice, and up to 23 s when edits were scattered (SPIKE-018).
- **Packed, every layout grows by under 2 KB a commit** of five property edits. Element files hold ten times the objects of the others.
- **The integrating repository needs maintenance.** With every merge commit loose, a merge after 10,000 earlier ones took 1.8 s; packed, 65 ms; with a commit-graph, 28 ms.
- **git's default automatic maintenance corrupted five of six repositories** that committed every 100 ms: its detached repack raced the commits. Run in the foreground, or turned off, it corrupted none.
- **A bare repository ignores a merge driver**, so a hosting service's merge button does not run it.

Scores:

| Rubric row | Element files | Partition files | One file |
| --- | --- | --- | --- |
| R10 Parallel agents | 3 | 2 | 1 |
| R1 False conflicts | 3 | 1, or 2 with the driver | 1, or 2 with the driver |
| R2 Silent damage | 3 | 3 | 3 |
| R13 Size in git | 2 | 3 | 1 |

R2 is 3 for every layout because no run produced a wrong graph; series G includes none of the scenarios that caused damage in earlier spikes.

Gram in git holds up at swarm scale in many files, not in one. Element files need nothing else. Partition files need work handed out by partition, or the driver. Swarms should merge as a tree, in a repository whose maintenance runs in the foreground and which is checked with `git fsck`.

### 4.11 Prefix partitions (SPIKE-019)

The first draft of section 5 left one choice open: element files, which merged best, or partition files, which were smallest and fastest to query. The spike separated the two choices inside it:
- how many elements share a file: 256 or 4,096 files named by identifier prefix, against one per element;
- how an element is written: on one line, or one property per line.

It ran SPIKE-018's swarm (simulated agents, merged as a tree), series A to C, an open through SPIKE-017's codec, and 1,000 commits of history.

| Layout | Scattered work, N = 10,000: false hunks | Series A to C, clean of 16 | Open | Packed after 1,000 commits | Commit |
| --- | --- | --- | --- | --- | --- |
| 256 or 4,096 files, one element per line | about 1,000 | 4 to 7 | 1.2 to 1.3 s | 2.1 to 3.4 MB | 44 to 53 ms |
| 256 or 4,096 files, one property per line | 47 | 9 to 11 | 1.2 to 1.3 s | 2.2 to 3.4 MB | 44 to 54 ms |
| One file per element | 0 | 15 | 2.75 s | 14.3 MB | 154 ms |

**What it showed:**
- **The format decides; the granularity does not.** One property per line removed about 95% of the false conflicts, at either granularity. 4,096 files instead of 256 changed the conflicts not at all, and cost 0.1 s per open.
- **What remains is structural**: whole elements added or removed side by side in one file. Only one file per element avoids it. In series A to C, the remaining failures were concurrent creations with readable identifiers, which minted prefixed identifiers place apart.
- **Every merged graph was right, and every real conflict was caught**, in every layout.
- **Partition files keep their costs low in either format**: the same open time, a quarter of the packed size of element files or less, commits three times as fast. Smaller files also stored scattered work more cheaply (11 MB against 55 MB for the 10,000 branches).
- **Line tools are the price.** In a partition file of property lines, neither a line nor a file is an element: `grep` returned no whole element, and `split` cut them.
- **Relate refuses a folder with a top-level `nodes/` folder** when it is opened through a codec, taking it for its own snapshot store.

Scores, property lines in partition files: R1 2, R4 1, R10 2, R11 2, R13 3.

**The layout can be one rule with a setting**: files named by a prefix of the identifier, one property per line, sorted keys. The number of prefixes runs from a few hundred to one per element, which is element files. The one-element-per-line stream file stays as the form for line tools and exchange, produced by a joiner.

### 4.12 Requests and follow-ups so far

Each item is marked *measured* when a spike showed it, *known* when it was already documented, or *pending* when it depends on a spike that has not yet chosen a direction. Requests to other projects are drafts. They are filed only on the project owner's decision.

**Relate**

- **A dangling link should be an error or a visible state**, not a new stub node. *Measured: SPIKE-010, B3.*
- **The vault should be safe to commit without its generated state**, or that state should be kept out of the tree: the manifest, id counters, commit counter, and the `index.md` and `log.md` views. *Measured: SPIKE-010, every vault scenario, and 82 lines rewritten by an open with no change.*
- **Opening a vault whose sidecar is missing should not fall back to an empty database** and write a JSON store into the vault. *Measured: SPIKE-010, Notes.*
- **An option to mint an `@id` when an element is created** (for example a UUIDv7), so that every element made through Cypher has a stable unique identifier before it is exported. *Measured why: SPIKE-013; the scheme is still a choice.*
- **Reading qualified identifiers (`graph.local`) as a graph and a local identifier**, when named graphs arrive (`RELATE_PREVIEW=ontology`), so that files written by graph load into named graphs. *Measured why: SPIKE-015; pending relate-gram's second phase.*
- **Reload only the files that changed**: let a folder codec decode one file and replace its elements, using the length, CRC and time the sidecar already records. *Measured why: SPIKE-017, where a one-file change cost a full open, 1.2 s at 100,000 elements.*
- **Name the path in an I/O error at open and checkpoint**, and find the transient `No such file or directory` seen right after a `git commit`. *Measured: SPIKE-017, Notes.*
- **Keep the lock files inside `.relate/`**, so that one ignore entry covers Relate's state beside a folder of files. *Measured: SPIKE-017.*
- **Embeddings declared as an index**: the source property and the model in the schema, the vectors computed and cached outside the data and used through a similarity predicate, as 1.8 proposes. *Measured why: SPIKE-016, where it was the only layout with no false conflict and no stale vector.*
- **Do not take a folder opened through a codec for a snapshot store because it has a top-level `nodes/` folder**, or document the reserved names. *Measured: SPIKE-019, Notes.*

**gram notation and tools** (tree-sitter-gram, gram-frame, the `gram` command)

- **A trailing comma in a record.** Without it, one property per line needs a leading-comma style, or appending a property also rewrites the line before it. *Measured: SPIKE-011, syntax check; the merge cost by inspection.*
- **Joining files that have header records.** A file has at most one record, so `cat` of two such files is a syntax error, which works against goal G2. *Known: demo 05.*
- **Labels as a visible node in tree-sitter-gram**, so that a syntax-aware merge driver can merge them as a set. The tree-sitter versions would also have to line up: relate-gram pins 0.25, Mergiraf uses 0.27. Needed only if a Mergiraf-based driver is chosen; SPIKE-014's driver, built on its own reader, did not need it. *Measured: SPIKE-014, Notes.*
- **A canonical formatter with an exact line-width rule**, if long or opaque properties go on their own lines, so that every writer breaks lines in the same places. *SPIKE-011 measured the layouts it would write.* SPIKE-016 found a width rule unnecessary for vectors, which exceed any width: the rule can be "opaque values last, on a line of their own, everything else on one line". *Measured: SPIKE-016.*
- **A rename record** (an alias from an old identifier to a new one), if identifiers derived from data are kept. *Measured as a convention: SPIKE-013, I8.*
- **Notation for a deletion (a tombstone), for a sparse statement as distinct from a definition, for a proposal (2.8), and for naming an element in another graph from a bridge.** None of these is a request yet; each becomes one only if a spike chooses that direction. SPIKE-012 used a reserved label and type for tombstones and found them needed only with union merging. SPIKE-014 found sparse statements unneeded for merging. SPIKE-015 wrote proposals and replies as gram subject patterns, and named elements in other graphs with qualified identifiers (`people.ada`); both are valid gram today, so neither needs a change to the notation, only a written convention for the proposal's record keys. *Tombstones pending a choice of union; the rest measured: SPIKE-015.*

**relate-gram (this repository's own follow-ups)**

- **A strict mode for `relate-gram check`** in which a reference-only node (`id.reference-only`) is an error, so that a merge that brings back a deleted node or attaches to an old name fails a CI gate. *Measured: SPIKE-010, B3 and C3; SPIKE-012, where it removed all silent damage from plain merges in every layout but B5.*
- **No sequential generated identifiers** (`n0…`, `r0…`) for anything created concurrently: export should mint unique identifiers for elements without an `@id`, and give every relationship one. *Measured: SPIKE-010, C1, where both branches wrote `r0`; SPIKE-013, where sequential identifiers collided on every concurrent creation and anonymous relationships were silently doubled under union.*
- **Export placement.** Export writes elements in the order they were created, so additions pile up at the end of each section. *Measured: SPIKE-010.* SPIKE-011 points to a canonical layout instead: by identifier, or one file per element.
- **A canonical layout, and a splitter and joiner** between a folder of element files and a single stream file: `export` and `normalize` writing a chosen layout, `check` reporting drift from it. *Measured: SPIKE-011 to SPIKE-014.* The driver writes canonical layout, so it needs one defined; which one is for phase 5.
- **A partition-aware layout and prefix delegation**, if hierarchical prefixes are chosen: one file per identifier partition, and a way to hand a sub-agent a prefix under the writer's own. *Measured: SPIKE-013, I9.*
- **A file-naming rule for element files** that handles unsafe characters, case-insensitive file systems (`Ada.gram` and `ada.gram` are one file on macOS) and the `name.kind.gram` convention, which reads `w1.rel.gram` as kind `rel`. *Measured for the convention: SPIKE-011, Notes; the rest by inspection.*
- **The one-definition rule** (ADR-001, ADR-004) stays under union merging: it is what reports two edits of one element. *Measured: SPIKE-012.* It needs no amendment for property-level merging, which a driver with the merge base does over full definitions. *Measured: SPIKE-014.* Proposals may still need a statement short of a definition. *Pending SPIKE-015.*
- **A merge driver command** (for example `relate-gram merge %O %A %B %P`) built on relate-gram's reader. It would merge by element and property with the base, detect exact renames, report references to deleted nodes, name the field in each conflict, and fall back to git's line merge on unreadable input. A helper should install it into a clone's git configuration. *Measured: SPIKE-014.*
- **Conflicts that show only the conflicting fields, where the element stood**, so that a driver's conflicts are no larger than git's. *Measured: SPIKE-014, conflict sizes.*
- **Qualified identifiers for named graphs** (`graph.local`), so that `cat` joins graphs and the strict check covers references across them, plus a check that every alias points at a defined element. *Measured: SPIKE-015.*
- **A proposal applier and an ownership check**, if owned graphs are chosen: read outboxes, apply by compare-and-set (by property for nodes, by version for relationships), append replies, forward through aliases; and check each commit's files against an `OWNERS` file. *Measured: SPIKE-015.*
- **A dangling-reference report that names the owner** of the graph holding the reference, so that a deletion across graphs reaches whoever must act. *Measured: SPIKE-015, B3 and D8.*
- **A provenance convention for stored vectors** (the model and a hash of the source text) and a check that reports stale vectors and vectors of another model. *Measured: SPIKE-016, F1, F3 and F4.*
- **An export option that keeps vectors off the element**: left out in favour of a declared index, or written to a vector graph of their own. *Measured: SPIKE-016.*
- **A merge rule for vectors in a merge driver**: recompute from the merged text when the model is available, otherwise report the vector as stale rather than conflict on it. *Measured: SPIKE-016, F1t.*
- **A gram folder codec**, so that Relate queries the files directly: in-process for hosts that link relate-gram, and as a `relate-codec/1` program for Relate's command-line tool, named in a committed `relate.yaml`. It should read partition files in parallel, keep the text of elements that did not change, put new nodes in their partition, and mint unique keys for new nodes and identifiers for new relationships. *Measured: SPIKE-017; the command-line path not tested (Relate 1.6 installed).*
- **Guidance for swarms**: commit partition or element files rather than one file; merge branches as a tree; where agents commit quickly, run git's maintenance in the foreground (`maintenance.autoDetach=false`) or turn automatic maintenance off and pack between bursts, write a commit-graph, and run `git fsck` in CI. *Measured: SPIKE-018, where detached maintenance corrupted five of six repositories.*
- **A merge driver fast enough for swarms**, in Rust on relate-gram's reader, if the driver is chosen: SPIKE-014's Python driver cost 2.4 s per merge on one 6 MB file. *Measured: SPIKE-018.*
- **Document that a hosting service's merge ignores the driver** (a bare repository does not run it), so it helps clones that merge, not pull requests merged on the service. *Measured: SPIKE-018.*
- **A layout rule with a granularity setting**: files named by identifier prefix, one property per line, sorted keys, from a few hundred prefixes down to one file per element, with a joiner to the one-element-per-line stream file. Avoid `nodes/` as a top-level folder name. *Measured: SPIKE-019.*

### 4.13 Ideas still to place

These were in the original outline and are not yet assigned to a spike:
- relationships in both ends' files (SPIKE-011 measured them with their source and by themselves);
- gram for structure and markdown for long text;
- a semantic `relate-gram diff` for review.

## 5. Summary for an RFC

Ten spikes measured how a property graph kept as gram files behaves in git: merges of two branches (series A to C), identity under concurrency, a merge driver, owned graphs, opaque values, querying through Relate, swarms of up to 10,000 branches, and files partitioned by identifier prefix. This section puts their results side by side, states the best choice on each layer of the problem (1.3) and why, and proposes the candidate directions for RFC-009.

### 5.1 The finalists, scored

Seven forms survived the spikes, each with the strict check of 4.12: a node referenced but never defined is an error. The markdown vault is the baseline.

- **Vault**: Relate's markdown vault without its hidden folder and derived views (SPIKE-010's best).
- **Stream file**: one gram file, one element per line, sorted by identifier, under plain git.
- **Stream file and driver**: the same, merged by a gram merge driver with the merge base (SPIKE-014).
- **Partition files**: one file per identifier prefix, one element per line, identifiers with hierarchical prefixes (SPIKE-013, SPIKE-018).
- **Element files**: one file per element, one property per line, sorted keys, a blank line between properties (SPIKE-011, SPIKE-012).
- **Prefix files**: partition files written like element files, one property per line, 256 to 4,096 files (SPIKE-019).
- **Owned graphs**: one file per graph, each with one writer; changes to another writer's graph go through proposals applied by compare-and-set, by property for nodes and by version for relationships (SPIKE-015).

| Rubric row | Vault | Stream file | Stream file and driver | Partition files | Prefix files | Element files | Owned graphs |
| --- | --- | --- | --- | --- | --- | --- | --- |
| R1 False conflicts | 2 | 1 | 2 | 1 | 2 | **3** | 2 |
| R2 Silent damage | 1 | 2 | 2 | 2 | 2 | 2 | 2 |
| R3 Conflict legibility | 2 | 2 | 2 | 2 | 2 | **3** | 2 |
| R4 Line tools | – | **3** | **3** | **3** | 1 | 2 | **3** |
| R5 Composition | – | **3** | **3** | **3** | **3** | **3** | **3** |
| R6 Division | – | **3** | **3** | **3** | 2 | 2 | **3** |
| R7 Diff locality | **3** | **3** | **3** | **3** | **3** | **3** | **3** |
| R8 Canonical stability | **3** | 2 | 2 | 2 | 2 | 2 | 2 |
| R9 Concurrent identity | 2 | 1 | 2 | 2 | 2 | 2 | 2 |
| R10 Parallel agents | – | 1 | 1 | 2 | 2 | **3** | 2 (est.) |
| R11 Query from files | – | 2 | 2 | 2 | 2 | 1 | 2 (est.) |
| R12 Fidelity | – | **3** | **3** | **3** | **3** | **3** | **3** |
| R13 Size in git | – | 1 | 1 | **3** | **3** | 2 | 3 (est.) |

How the scores were reached:
- **R1.** Out of 16 independent-edit scenarios, the stream file merged 5 cleanly, element files 15 (the false conflict was A11), and the driver and owned graphs all 16. At swarm scale, element files never conflicted falsely. Files with one element per line conflicted on adjacent lines whenever work was scattered across the graph: a quarter of merges at 1,000 agents.
- **R2.** Plain git merges a deleted node's new relationship (B3) and a reference to a renamed node's old name (C3) cleanly, in every layout. The strict check catches both, so every gram form scores 2, the check being tooling. Element files and the driver still miss B5, a relationship's type changed against a new property. Owned graphs miss nothing in the series, but deletions across owners still need the check.
- **R3.** Element files put a conflict in a file named after the element, on the property's line. The driver names the field but shows the whole element on both sides.
- **R4 and R6.** Line tools see whole elements only when an element is one line. With element files, the file is the element: `ls`, `cat`, `mv` and `grep -l` work on whole elements, and a graph is divided by moving files rather than by `split`.
- **R8.** Writing an unchanged graph gives the same bytes, but only while the files are canonical. A non-canonical line is rewritten by the next write through Relate (SPIKE-017).
- **R9.** Identifiers minted without coordination (random, hashed, or with a writer's hierarchical prefix) merged all nine concurrent-creation scenarios in element files, partition files, with the driver, and in owned graphs. In a plain stream file, identifiers also decide where new lines land, and merged only 1 or 2 of 9. Minting is a convention, so 2.
- **R10.** 10,000 branches merged as a tree in about 12 minutes in element files with no false conflict. Partition files needed work handed out by partition, or the driver. The stream file cost 6 MB per merge, and the Python driver 2.4 s per merge on it. Owned graphs have no git conflicts by construction, but were not run at scale.
- **R11.** An open of 100,000 elements took 1.2 s from one file or partition files, 3.2 s from element files. A change to one file costs a full open.
- **R12** follows from the notation: every form is gram that relate-gram loads and exports, so the conformance collection applies unchanged. It was not measured layout by layout.
- **R13.** Packed, every form grows by under 2 KB a commit of five property edits. Partition files were smallest in every measure, element files held ten times the objects, and one file needed packing to stay usable (16 s for one element's history).
- **Prefix files** (SPIKE-019) kept about 5% of the false conflicts of partition files at swarm scale: 47 false hunks against about 1,000 at 10,000 branches with scattered work. What remained was whole elements added or removed side by side. They opened, stored and committed like partition files. Neither a line nor a file is an element in them, so line tools score 1. A graph is divided by moving files, which are valid on their own, so division scores 2.
- *est.* marks scores reasoned from a measured neighbour rather than measured: owned graphs are files with one element per line, like partition files.

**No form wins every row.** Element files lead on merging (R1, R3, R10). Files with one element per line lead on line tools and division (R4, R6). Partition and prefix files lead on querying and size (R11, R13). Prefix files come within a few false conflicts of element files on merging, at the cost of line tools. The rest tie.

### 5.2 The best choice on each layer

**Layout: files named by identifier prefix, one property per line.**
- One file is out as the committed form: false conflicts on any neighbouring edit, 6 MB written per merge, and a slow history (SPIKE-011, SPIKE-018).
- The format inside a file decides the false conflicts; the number of files hardly matters (SPIKE-019). One property per line, with sorted keys, removed about 95% of them in partition files. 256 or 4,096 files gave the same result.
- The number of files decides the costs. Up to a few thousand files open as fast as one (1.2 to 1.3 s) and take a quarter of the packed size of element files or less. 100,000 element files took 2.75 s to open, needed a rule for file names (identifiers that are not safe file names, case-insensitive file systems), and committed three times slower.
- So the layout can be one rule with a setting: files named by a prefix of the identifier, from a few hundred prefixes down to one file per element. Element files are the limit of that setting: no false conflict at all (the last few are whole elements added or removed side by side), at the costs above.
- Line tools are the price. In files of property lines, `grep` and `split` do not return whole elements. The one-element-per-line stream file stays the form for line tools, exchange, pipes and bulk writing: every layout is gram that `cat` joins, and a joiner and splitter convert.
- Hash order and blank lines between elements gained little (SPIKE-011).

**Identity: minted where tools create, readable where people write.**
- Sequential generated identifiers collide on every concurrent creation, so export should mint unique ones, and every relationship needs one: an anonymous relationship can be silently doubled (SPIKE-013).
- Identifiers with a hierarchical prefix (`p1_2_7`) need no coordination, delegate cleanly to sub-agents, and sort a writer's new elements into its own partition.
- Identifiers derived from data treat equal data as one element, and a rename through the identifier breaks references made on another branch. A name belongs in a property; an alias record covers the renames that must happen.
- Elements created through Cypher get their identifiers from whatever writes the files (SPIKE-017).

**Merge: plain git and a strict check as the floor, a driver as the upgrade.**
- The strict check after every merge, as a CI gate, removed all silent damage plain git leaves, except B5 (SPIKE-012).
- `merge=union` is not worth its costs. It needs tombstones, splices multi-line blocks, always commits, and is ignored by hosted merges. Its gains appear only in one file, which is out on other grounds.
- The merge driver merged every independent edit in every layout and caught B3 and C3 inside one file. It must detect renames exactly, never by similarity (SPIKE-014). Hosting services and jj do not run it, so it improves merges made in a clone and cannot be relied on.
- The rule that an element is defined once stays (ADR-001, ADR-004). Merging by property needs the merge base, which a driver has, not sparse statements.

**Workflow: the files are read and written by tools that keep them canonical.**
- A gram folder codec lets Relate query the files directly, with no import step: 1.2 s per open at the target size (SPIKE-017). Relate could make a one-file change cheap by reloading only changed files.
- The writer owns the canonical form. A check in CI that reports drift, and `relate-gram normalize`, keep hand edits from spreading reformatting into unrelated diffs.
- Nothing derived belongs in the edited files: no index, counters, digests or views (SPIKE-010).
- Swarms should merge their branches as a tree, in a repository whose maintenance runs in the foreground and which is checked with `git fsck`: git's detached automatic maintenance corrupted repositories that committed every 100 ms (SPIKE-018).

**Composition: owned graphs for data with one natural writer.**
- Owned graphs with proposals were the only setup with no false conflict and no silent damage in the series, and with no git conflict at all, so hosted merges are safe. The cost is steps: a proposal, a merge and an owner's commit per change to a neighbour, and a present owner (SPIKE-015).
- They fit generated and partitioned data, where one writer per graph is natural. One shared graph fits many writers editing the same elements.
- Nothing in them needed the database: they are a convention over files plus a tool that applies proposals. Bridges are graphs of their own, as most prior art does.
- Annotations fit as a graph of their own, which the check reports as orphans when their target goes.

**Opaque values: a declared index, not stored vectors.**
- Embeddings computed from an element's own text belong in a declared index (the source property and the model), cached outside the files. It was the only layout with no false conflict and no stale vector, and it keeps the repository at the size of the text (SPIKE-016).
- Vectors that are the only copy of their information stay in the files, last, on a line of their own, with provenance (the model and a hash of the source text) so that a check can report stale ones.

### 5.3 What changed from the survey's hypotheses

The survey (3.6) proposed seven directions before any measurement:
- **Confirmed:**
  - identifiers that cannot collide;
  - a merge driver as the upgrade;
  - separate graphs for many writers;
  - nothing derived in the edited files;
  - a check after every merge.
- **Reversed:**
  - one element per line in one file, sorted by a scattering identifier: hash order gained nothing, and one file failed at scale;
  - `merge=union` as the plain-git mechanism: element files did better without it.
- **Not tested:**
  - a semantic `relate-gram diff`;
  - long text beside the structure.

### 5.4 RFC-009's open questions

| Question | Answer from the spikes |
| --- | --- |
| 7.1 What counts as the same element across branches | An identifier minted without coordination, or a written identifier where people write. Not a key derived from data. Answered (SPIKE-013). |
| 7.2 Whether a relationship is stored with one endpoint, with both, or by itself | By itself in element files; with its source's prefix in partition files, so it sorts beside its source. Both ends was not measured. Mostly answered (SPIKE-011, SPIKE-018). |
| 7.3 Whether long text belongs with the structure | Not measured. Open. |
| 7.4 Whether the canonical form is enforced or only produced | Produced by whatever writes the files (export, the codec, `normalize`) and reported by a check in CI; enforced only where a team chooses a hook. Answered (SPIKE-017). |
| 7.5 How opaque values are kept from spoiling the files | A declared index for derived embeddings; the rest last, on their own line, with provenance. Answered (SPIKE-016). |
| 7.6 Whether one element per line can coexist with merging by property | Not in the committed files under plain git. One property per line merges by property, in element files or in files by prefix, and the one-element-per-line stream file is produced from them for line tools. A driver with the merge base merges by property in any layout. Answered (SPIKE-011, SPIKE-014, SPIKE-019). |
| 7.7 Whether the one-definition rule can stay | Yes. Answered (SPIKE-012, SPIKE-014). |
| 7.8 What a bridge may contain and who owns it | A graph of relationships between elements of other graphs, with its own owner; endpoints checked by the strict check. Mostly answered (SPIKE-015); statements that two elements are the same were not tested. |
| 7.9 How a query sees several graphs | `cat` of graphs with qualified identifiers gives one graph to query. Querying one graph at a time waits on named graphs in relate-gram's second phase. Partly answered. |
| 7.10 Whether annotations become a graph of their own | They fit as one, with no proposals needed. Answered (SPIKE-015). |

**Questions the spikes raised:**
- **Element files or partition files.** This was the main choice left after the first draft of this section. SPIKE-019 answered it: they are one layout at different settings, and the format, one property per line, is what makes either merge. What is left is the default setting: a few thousand prefixes at 100,000 elements cost nothing measurable over 256, and stored scattered work more cheaply.
- **Line tools on the committed files.** With one property per line, line tools need the joined stream file. Whether that is acceptable for goal G1 is a judgement for the RFC.
- **B5.** A relationship whose type changes on one branch while the other sets a property merges silently in element files and under the driver. Only versioned relationships in owned graphs caught it. Whether that is damage depends on whether a relationship's type is part of its identity.
- **Real agents.** The swarms were simulated, and their conflicts resolved by a harness that knew the answer.
- **A fast driver.** If the driver is part of the direction, it needs rewriting for speed: in Rust, on relate-gram's reader.

### 5.5 Problem statement and candidate directions for RFC-009

**Problem statement.** A Relate graph kept as gram files in git should merge like code: independent edits from long-lived branches, made by people or by thousands of agents, combine with plain git, and anything git cannot see is caught by a check rather than merged silently. The files remain the source of truth, editable with ordinary tools and queryable by Relate without an import step.

**Common to every direction** (each measured):
- gram, written in a canonical layout by every tool that writes it, joined by `cat` into one stream file for exchange;
- unique identifiers for every element created concurrently, relationships included: minted with a hierarchical prefix where tools and agents create, readable where people write, names in properties;
- the strict check after every merge, as a CI gate;
- nothing derived in the files; embeddings as a declared index;
- a gram folder codec so that Relate queries the files;
- guidance for swarms: merge as a tree, maintain the repository in the foreground, check with `git fsck`.

**Direction 1: prefix files.** Files named by a prefix of the identifier, one property per line, sorted keys, with the number of prefixes as a setting whose limit is one file per element. It meets the merge goals with plain git, apart from elements added or removed side by side, which only the limit setting removes. It keeps the opening and size of partition files at ordinary settings. Line tools work on the joined stream file, not on the committed files.

**Direction 2, beside it: owned graphs with proposals.** For data with one natural writer per graph (generated, imported or delegated), one graph per writer, bridges as graphs, and proposals for changes across owners. Its cost is steps per change and a present owner; it needs named graphs for querying graphs apart.

**Upgrade for any direction: a gram merge driver** with the merge base and exact rename detection, installed per clone, never relied on.

**Alternatives set aside, with evidence:**
- `merge=union` with tombstones (SPIKE-012);
- one stream file as the committed form (SPIKE-011, SPIKE-018);
- identifiers derived from data (SPIKE-013);
- embeddings stored as data by default (SPIKE-016);
- Relate's vault as it is, the baseline (SPIKE-010).

**A lean, not a decision.** Direction 1 as the committed form of every graph, with owned graphs where data has one natural writer. The fork between element files and partition files that the first draft of this section left open is a setting (SPIKE-019). The ADR should choose its default and the rule for file names; a few thousand prefixes at 100,000 elements is where the measurements point. Goal G1 is then met by the stream file rather than by the committed files, which the RFC should state.

**Requests by audience** are in 4.12:
- **Relate:** ten requests. Among them: a dangling link as an error, a vault safe to commit, minted identifiers, reloading only changed files, embeddings as a declared index.
- **gram notation and tools:** among them, a trailing comma in records, joining files that have header records, and a canonical formatter.
- **relate-gram:** the strict check, minted identifiers on export, a prefix layout with a granularity setting and a splitter and joiner, the folder codec, the driver, the proposal applier, provenance for vectors and swarm guidance.

Requests to other projects are drafts until the project owner decides to file them.

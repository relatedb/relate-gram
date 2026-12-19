# Shared brief for survey researchers

Context. Relate is an embedded Cypher (property graph) database. We are designing how a Relate graph is kept as text
files in git. Decided: the FILES are the source of truth (Relate is a tool for querying them); only nodes and
relationships are versioned; target size ~100,000 elements; plain git is strongly preferred, and hand editing with
ordinary tools (editor, grep, sed, cat, split, head, tail) must work. Specialized tooling (merge drivers, semantic diff,
a dedicated merge command) is welcome only as an optional upgrade. A key motivation: agents (including large swarms)
make long-lived divergent branches normal. Several databases now offer git-like branch/merge inside the database, but
that makes the files private storage that cannot be hand edited. We want both.

The candidate text notation is gram (https://github.com/gram-data/tree-sitter-gram), e.g.
  (ada:Person {name: "Ada"})
  (ada)-[:WORKS_ON {since: date`2025-03-01`}]->(relate)

Five layers of the problem (use these as headings when describing what a system teaches):
1. Layout: how many files, how split, ordering, lines per element, canonical form.
2. Identity: how an element is named so both branches mean the same element; concurrent creation; renames.
3. Merge: plain git line merge, git merge driver, semantic three-way merge, CRDTs.
4. Workflow: who writes the files (hand, tool, database export), how the system reads them.
5. Composition: assembling one dataset from parts written separately (overlays, named graphs, layers).

Rubric. Score each system 0-3 on each criterion, with a one-line justification. 3 = meets with plain git and standard
tools; 2 = meets only with optional tooling or a convention people must follow; 1 = partly; 0 = no, or only by giving
up hand editing. Use "n/a" or "?" honestly when unknown.
- R1 False conflicts: independent edits (different records, different fields of one record, additions) merge without conflict.
- R2 Silent damage: a clean merge never yields invalid data or a wrong result (e.g. reference to a deleted record, duplicate id).
- R3 Conflict legibility: real conflicts are small and say which record/field conflicts.
- R4 Line tools: grep/sed/head/tail give correct whole-record results.
- R5 Composition: concatenating valid files gives valid data with the union.
- R6 Division: splitting files at record boundaries gives valid pieces.
- R7 Diff locality: a one-field change is a one-line diff.
- R8 Canonical stability: deterministic serialization; unchanged data re-serializes byte-identically.
- R9 Concurrent identity: two branches creating records do not collide; renames survive merges.
- R10 Parallel agents: many writers in parallel; combining cost scales with change size, not writer count.
- R11 Query from files: the system answers queries directly from the files, quickly at ~100k records.
- R12 Fidelity: typed values, relationships and their properties survive round trips.
- R13 Size in git: repository size and diff speed stay reasonable at ~100k records over many commits.

Rules.
- Research current (late 2026) facts with web search and official docs/source. Cite a URL for every non-obvious claim.
- Mark anything you could not verify as unverified. Do not invent version numbers, features or statistics.
- Do not install software or change anything outside the scratchpad. Reading docs and source online is enough.
- Write your full report as markdown to the file path given in your task. Per system: what it is (2-4 sentences);
  how it handles each of the five layers; the rubric table; what gram/Relate should copy or avoid; sources.
  End with a short cross-system "lessons" section.
- Your final message: a summary of under 300 words with the most important lessons and the file path.

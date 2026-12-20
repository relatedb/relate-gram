---
id: SPIKE-010
title: Merge Baseline for Today's Text Forms
status: done
rfcs: [RFC-009]
created: 2026-12-19
---

# SPIKE-010: Merge Baseline for Today's Text Forms

## 1. Question

How do today's text forms of a Relate graph behave when two git branches are merged with plain `git merge`? The forms are:
- gram files written by relate-gram, by hand and by export;
- Relate's JSON snapshot;
- Relate's markdown vault.

This gives the baseline row of RFC-009's rubric for false conflicts, silent damage, conflict legibility, diff locality, canonical stability and concurrent identity (R1, R2, R3, R7, R8, R9), and first evidence for RFC-009 open question 7.6 (one element per line against merging by property).

## 2. Method

A harness (`harness/`, Python, standard library only) runs series A, B and C of the merge scenario suite from the design note `design/notes/2026-12-19-relate-gitops.md` (section 2.6): 24 scenarios, each written as graph operations.

**Base graph.** Every scenario starts from a small graph: five nodes and two relationships, plus extra elements for some scenarios. Every element carries its identifier as an `id` property, so that stores without gram identifiers can be compared with gram files.

**One run.** For each format and scenario the harness:
1. writes the base and commits it;
2. makes branches `a` and `b`, applies each side's operations, and commits;
3. merges `b` into `a` with plain git (default `ort` strategy, no attributes, no drivers);
4. reads the result back and compares it with the expected graph.

**Classification.** Each result is one of:

| Label | Meaning |
| --- | --- |
| ok | clean and correct |
| FC | false conflict: conflicts where the scenario expects a clean merge |
| c | expected conflict |
| MISS | missed conflict: clean merge where a conflict was expected |
| WRONG | clean and wrong |

**Comparing graphs.** Results are compared through relate-gram's export, which writes one element per line. The harness parses those lines into a canonical, order-free form and drops relationship identifiers (Relate's stores have none).

**The tool.** `tool/` is a small Rust program, `gramtool`, built on relate-gram and on the `relate` 1.7 library. It loads gram, runs Cypher, exports gram, and opens or creates JSON and markdown stores. Every format goes through the same Relate version.

**Formats:**

| Name | Written by | In git |
| --- | --- | --- |
| `gram-text-end` | minimal line edits, as a person makes them; new elements appended at the end of their section | the gram file |
| `gram-text-sorted` | the same, with new elements inserted in identifier order | the gram file |
| `gram-export` | load, Cypher, export: relate-gram as it is today | the gram file |
| `relate-json` | Relate's JSON store, written through Cypher | everything except lock files |
| `vault` | Relate's markdown vault, written through Cypher | everything except lock files |
| `vault-no-sidecar` | the vault | its hidden `.relate/` folder left out of git |
| `vault-no-sidecar-no-views` | the vault | `.relate/`, `index.md` and `log.md` left out of git |

**Edit sizes.** A second mode (`--edits`) measures what one small edit changes in git: no change at all (E1), one property set (E3), one node created (E4), one relationship created.

To reproduce:

```bash
cd design/spikes/SPIKE-010-merge-baseline/tool && CARGO_TARGET_DIR=../../../../target cargo build --release
cd ../harness && python3 run.py ../../../../target/release/gramtool /tmp/spike010
python3 run.py ../../../../target/release/gramtool /tmp/spike010 --edits
python3 report.py /tmp/spike010
```

`results/` holds the run recorded here: `results.json`, `edits.json` and `report.md`, which includes the size of every conflict.

## 3. Time-box

One day. Used: about half a day, including the harness, which later spikes reuse.

## 4. Notes

- 2026-12-19: **Comparing through relate-gram's export.** Graphs are compared through relate-gram's export, read by the same `relate` 1.7 library for every format, rather than through Relate's own CLI. The installed CLI is 1.6, and relate-gram links 1.7.
- 2026-12-19: **A vault without its sidecar opens empty.** When the hidden `.relate/` folder is missing, `Database::open` with no codec named reads the vault as an empty database. It then writes a JSON store (`graph.json`, `manifest.json`, `wal/`) into the vault folder, with no error. With the markdown codec named, the vault opens correctly, and the open recreates `.relate/`. The vault variants here always name the codec.
- 2026-12-19: Relate 1.6 and 1.7 name the vault's sidecar `.relate/`, not `.cypherlite/` as ADR-0406 has it.
- 2026-12-19: **The JSON store is one line.** `graph.json` holds the whole graph on one line.
- 2026-12-19: **Relationship identities in the stores.** Scenario relationships carry an `id` property in every format, so that operations can find them in stores that have no relationship identifiers.
- 2026-12-19: **Classifying stores that open but cannot be exported.** A merged vault that opens but cannot be exported with `id` as its identity was first labelled "does not load". It is reclassified as clean and wrong, or as a missed conflict: such a store holds a node with no `id` (a stub) or two nodes sharing one.
- 2026-12-19: **Relate 1.7 has a folder codec.** A plug-in through which a store reads and writes its files: `relate::folder_codec`, with the store's `relate.yaml` naming `folder.codec`. It is a candidate route for Relate to query gram files directly (RFC-009 goal 3.8), and deserves its own spike.

## 5. Findings

### 5.1 Results by scenario

| Scenario | gram-text-end | gram-text-sorted | gram-export | relate-json | vault | vault-no-sidecar | vault-no-sidecar-no-views |
| --- | --- | --- | --- | --- | --- | --- | --- |
| A1 distant nodes | ok | ok | ok | FC | FC | FC | ok |
| A2 two properties, one node | FC | FC | FC | FC | FC | ok | ok |
| A3 property and label | FC | FC | FC | FC | FC | FC | ok |
| A4 both create a node | FC | FC | FC | FC | FC | FC | ok |
| A5 relationships from one node | FC | FC | FC | FC | FC | FC | FC |
| A6 parallel relationships | FC | FC | FC | FC | FC | FC | FC |
| A7 relationship to an edited node | ok | ok | ok | FC | FC | FC | ok |
| A8 adjacent nodes | FC | FC | FC | FC | FC | FC | ok |
| A9 both create 100 nodes | FC | ok | FC | FC | FC | FC | ok |
| A10 delete; edit a neighbor | FC | FC | FC | FC | FC | FC | ok |
| A11 remove one property; set another | FC | FC | FC | FC | FC | FC | FC |
| A12 the same change on both | ok | ok | ok | ok | FC | ok | ok |
| B1 one property, two values | c | c | c | c | c | c | c |
| B2 delete; edit | c | c | c | c | c | c | c |
| B3 delete; add a relationship to it | MISS | MISS | MISS | c | c | c | MISS |
| B4 one identifier, two contents | c | c | c | c | c | c | MISS |
| B5 retype; set a property | c | c | c | c | c | c | c |
| B6 move one end two ways | c | c | c | c | c | c | c |
| C1 anonymous relationships | FC | ok | FC | FC | FC | FC | ok |
| C2 rename; edit | FC | FC | FC | FC | FC | ok | ok |
| C3 rename; reference the old name | WRONG | WRONG | WRONG | c | c | c | ok |
| C4 same person, two identifiers | FC | ok | FC | FC | FC | FC | FC |
| C5 merge a duplicate; edit it | c | c | c | c | c | c | c |
| C6 change the vault's key; edit | FC | FC | FC | FC | FC | FC | FC |

| Format | ok (of 16 clean) | false conflicts (of 16) | conflicts caught (of 7) | conflicts missed (of 7) | C3 |
| --- | --- | --- | --- | --- | --- |
| gram-text-end | 3 | 13 | 6 | 1 | wrong |
| gram-text-sorted | 6 | 10 | 6 | 1 | wrong |
| gram-export | 3 | 13 | 6 | 1 | wrong |
| relate-json | 1 | 15 | 7 | 0 | conflict |
| vault | 0 | 16 | 7 | 0 | conflict |
| vault-no-sidecar | 3 | 13 | 7 | 0 | conflict |
| vault-no-sidecar-no-views | 11 | 5 | 5 | 2 | clean and correct |

Sixteen scenarios expect a clean merge: A1–A12, C1, C2, C4 and C6. Seven expect a conflict: B1–B6 and C5. C3 accepts either a conflict or a clean, correct merge, so it has a column of its own. (An earlier version of this table counted C3 with the conflicts when it conflicted and with the clean merges when it merged clean, which gave the last row 12 of 16.)

### 5.2 What one small edit changes in git

| Format | No change (E1) | Set one property (E3) | Create one node (E4) | Create one relationship |
| --- | --- | --- | --- | --- |
| gram (all three) | nothing | 1 line out, 1 in | 1 line | 1 line |
| relate-json | nothing | 3 files: the one-line `graph.json`, `manifest.json`, a renamed write-ahead log file | the same 3 files | the same 3 files |
| vault | 3 files, +82 −11 lines | 5 files, +87 −15 | 7 files, +97 −13 | 5 files, +92 −15 |
| vault-no-sidecar | `log.md`, +1 −6 | 2 files, +2 −6 | 4 files, +8 −6 | 2 files, +4 −5 |
| vault-no-sidecar-no-views | nothing | 1 line out, 1 in | one new 5-line file | 3 lines in the source node's file |

### 5.3 Observations

1. **git conflicts on adjacent lines, not only on the same line.** Two changes with no unchanged line between them are one conflict. With one gram element per line, this makes every pair of neighboring elements a conflict:
   - A8: edits to two adjacent nodes;
   - A10: a deletion next to an edit;
   - A4, A5, A6, A9 and C1: two additions at the same place.

   It also means two edits to one element always conflict, because the element is one line (A2, A3, A11, C2). Only changes to elements with an untouched line between them merged (A1, A7).

2. **Placement by identifier helps, but only when identifiers are far apart.** Inserting new elements in identifier order rather than at the end fixed:
   - A9, where 100 `a…` and 100 `b…` nodes land in separate places;
   - C1, where two anonymous relationships have different source nodes;
   - C4, where `ada_l` and `lovelace` sort apart.

   It did not fix A4: `dee` and `eve` both sort between `cy` and `gram`, so they collide. Readable identifiers cluster.

3. **A deleted node comes back silently, in gram and in the vault (B3).** One branch deletes a node and the other adds a relationship to it. The merge is clean in plain text in both forms:
   - **gram:** the load creates an empty placeholder node. `relate-gram check` reports `id.reference-only` as a warning and exits 0, so a check in CI would pass.
   - **The vault without its derived files:** the vault re-creates the deleted project as a stub node whose only property is the `name` taken from the link.

   The same mechanism makes C3 wrong in gram: a relationship added to a node's old name after another branch renamed it attaches to a new, empty node.

4. **The vault's own layout merges well. Its derived files and sidecar are what conflict.**
   - **As committed:** every one of the 24 scenarios conflicted, all of them in `.relate/manifest.json`, and most of them in `log.md` too. Even A12, the same change on both branches, conflicts, because the manifest records a commit counter.
   - **With the sidecar and the two views left out of git:** the same vault merged 11 of 16 clean scenarios cleanly, and C3 cleanly and correctly. One file per node with one property per line keeps different properties of one node apart (A2, A3), and keeps neighbors apart (A8, A10).

   Its remaining false conflicts come from three places:
   - relationships listed under their type in the source node's file (A5, A6);
   - identity by file name, so a change to `name` is a file rename plus an edit (A11, C6);
   - two nodes with one name (C4).

   That configuration is not supported today. It needs the markdown codec named at every open (Notes, 2026-12-19).

5. **Identity by name in the vault has two faces.**
   - **C4:** two branches that create the same person with different identifiers but one name get one file, `Lovelace.md`, and a conflict. That is a useful catch of a probable duplicate.
   - **B4:** two branches that create one identifier with different names get two files and two nodes that share an `id`, with no conflict.

   Which outcome is right depends on what identity means: RFC-009 open question 7.1.

6. **Relate's JSON store is a single line, so it is safe only by refusing everything.** It conflicted on every scenario except A12, and so never merged into a wrong graph. Every conflict is the whole graph on both sides.

7. **Conflicts in gram are small and readable.** All but one were a single hunk of one to four lines in the one file, showing each side's version of the element. A9, two blocks of 100 additions, was the exception. The conflict shows which element is in conflict, but not which property.
   - **JSON store:** each conflict is the whole graph, twice, on one line.
   - **Vault:** each conflict spans two or three files, mostly derived ones; the largest, A9, had 1,598 conflicting lines in its regenerated index and log.

8. **Writing without changing anything changes the vault.** Opening a committed vault and checkpointing it with no statements rewrote 82 lines of `.relate/manifest.json` and `.relate/schema/schema.cypher`, and rewrote `log.md`. gram and the JSON store were byte-identical.

### 5.4 Baseline scores

These criteria were measured by this spike. The rest are for later spikes.

| Criterion | gram-export (today) | gram-text-sorted | relate-json | vault | vault-no-sidecar-no-views |
| --- | --- | --- | --- | --- | --- |
| R1 false conflicts | 1 (3 of 16) | 1 (6 of 16) | 0 (1 of 16) | 0 (0 of 16) | 2 (11 of 16, by a convention not supported today) |
| R2 silent damage | 1 (B3, C3; `check` only warns) | 1 (same) | 3 (by refusing every merge) | 3 (same) | 1 (B3 stub, B4 duplicate) |
| R3 conflict legibility | 2 (one small hunk naming the element) | 2 | 0 (the whole graph on one line) | 1 (mostly derived files) | 2 |
| R7 diff locality | 3 | 3 | 0 | 0 | 3 |
| R8 canonical stability | 3 | 3 | 3 | 0 | 3 (in git; the working tree's sidecar still changes) |
| R9 concurrent identity | 0 (C1 collides on `r0`; C2 conflicts; C3 wrong) | 1 (C1, C4 fixed by placement) | 0 | 0 | 2 (C1–C3 clean; key changes conflict) |

## 6. Conclusion

**The baseline to beat.** Relate's JSON store and its vault as committed merge almost nothing. The JSON store is one line. The vault keeps derived views and engine state in the tree, so every merge conflicts in them. gram as relate-gram writes it today gets local diffs and small, readable conflicts. But its one-element-per-line layout conflicts whenever two changes touch the same element or neighboring elements, and its merges can bring back a deleted node without warning.

**What this means for RFC-009:**
- **Open question 7.6 gets concrete evidence.** Under plain git, a merge unit of one line per element conflicts on adjacent elements as well as on the same element. Either elements must be separated by lines no edit touches, or properties must have lines of their own, as in the vault. A layout spike should measure both: elements separated by a blank line, and one property per line within an element.
- **Placement matters, but readable identifiers cluster.** Inserting in identifier order fixed bulk additions and anonymous relationships, but not two readable identifiers that sort next to each other. Identifiers that scatter (random or hashed) are worth measuring alongside.
- **The cheapest fix for silent damage is to make the check strict.** It is the same in gram and in the vault: a reference to a node that no longer exists quietly creates one. A check that fails on a reference-only node after a merge would turn B3 and C3 into reported conflicts, with no change to plain git. This is a candidate for a strict mode in `relate-gram check`, and a request for the vault: a dangling link should be an error or a visible state, not a new node.
- **The vault's layout is a strong comparison point once its derived files and sidecar are out of git.** It should be kept as a comparison in the layout spikes, not set aside.

Text for RFC-009, section 2 or an appendix:

> Measured on 24 merge scenarios with plain git (SPIKE-010): Relate's JSON store merged 1 of 16 independent-edit scenarios cleanly, and its markdown vault 0 of 16, because of derived files and engine state in the tree; with those left out of git, the vault merged 11 of 16. gram as exported today merged 3 of 16: one element per line conflicts whenever two changes touch the same or adjacent elements. Both gram and the vault silently brought back a deleted node when another branch added a relationship to it.

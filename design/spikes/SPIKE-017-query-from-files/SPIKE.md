---
id: SPIKE-017
title: Querying the Files - gram as a Relate Folder Codec
status: done
rfcs: [RFC-009]
created: 2026-12-19
---

# SPIKE-017: Querying the Files: gram as a Relate Folder Codec

## 1. Question

If the gram files in git are the truth, Relate has to answer queries over them without an import step that someone must remember to run. RFC-009's goal G8 asks for exactly that: at 100,000 elements, either loading is fast enough to run on every invocation, or Relate reloads only what changed. Rubric row R11 measures it (load time at 100,000 elements, and time to reflect a change to one file), and scenario G3 of the design note is the test.

Relate 1.7 offers a way to do it. A *folder codec* is a plug-in that turns a folder of files into a graph when Relate opens the folder, and turns the graph back into files at a checkpoint. Relate's markdown vault is one; Relate 1.7 makes the interface public (`relate::folder_codec`) and lets a host pass its own codec when it opens a folder.

The question is whether a gram folder codec meets G8, and at what cost:
- how long an open takes at 100,000 elements, with and without Relate's sidecar state, and in three layouts (one file, partition files, one file per element);
- whether a change made outside Relate (an editor, `sed`, a git merge) is seen at the next open, and how long that takes;
- what a write through Cypher does to the files: which change, how large the diff is, and whether an open with no change leaves them byte for byte (rubric R8);
- whether a fresh clone, which has no sidecar, opens correctly.

## 2. Method

**The codec.** `tool/` is a Rust program (`gramcodec`) holding a minimal gram folder codec for Relate 1.7, about 300 lines:
- *select*: every `*.gram` file in the folder.
- *decode*: joins all selected files into one text and reads it with `gram-frame` (the reader relate-gram uses). A node's gram identifier becomes its folder key, the identity Relate keeps across opens. A relationship's identifier is kept as an `@id` property. Values: integers, decimals, booleans, strings and arrays; anything else is refused.
- *encode* (at a checkpoint): writes the whole graph back in a canonical form, one element per line, nodes before relationships, each sorted by identifier, record keys sorted. Each element stays in the file that holds it. A new relationship goes beside its start node. A new node goes to the folder's only file if there is one, otherwise to `new.gram`. Relate gives new nodes no key, so the codec mints one (`new_<id>`).
- *check*: admits every change.

It does not handle annotations, typed values, header records, anonymous nodes or vectors. The same tool also times two baselines: `relate_gram::load` of the files into an in-memory database on every invocation, and a database in Relate's own store format, loaded once and then opened.

**Data.** `harness/gen17.py` writes N nodes (`(p000123:Person {age: …, city: …, n: …, name: …})`) and N `KNOWS` relationships between random nodes, each with an identifier, in the codec's canonical form. N = 50,000, so 100,000 elements and 6.1 MB of gram. Three layouts of the same lines:
- `one`: one file;
- `parts`: 64 partition files, a node in partition *n* mod 64, a relationship with its start node;
- `elements`: one file per element, in 256 directories.

**Steps.** `harness/run17.py` puts each layout in a git repository, with `.relate/`, `.relate.lock` and `.relate.writer` in `.gitignore`, and runs:
1. three opens with no sidecar, then three with it, each followed by four queries (two counts, a two-hop expansion, a grouping);
2. an outside edit to one line with `sed`, then an open that reads the changed property;
3. an open and a checkpoint with no change, then `git status`;
4. a Cypher `SET` of one property, a `CREATE` of a node and a relationship, and a `DETACH DELETE` of a node, each followed by a checkpoint, `git diff --numstat` and a commit;
5. two branches that each change one node's line with `sed`, merged by plain git, then an open that reads both;
6. a `git clone` (no sidecar) and an open of the clone.

`harness/report17.py` writes `results/report17-50000.md` from `results/run17-50000.json`. Times are wall-clock on an 18-core Apple-silicon laptop, release build, medians of three where repeated.

**Two side measurements.** `gramcodec decode DIR` times the codec's decode alone, and `gram-frame`'s reading of the same files, both as one text and one file per thread (`results/decode17-50000.jsonl`). With `GRAMCODEC_TRACE` set, the codec reports each call Relate makes and its time (`results/trace17-50000.txt`). `harness/probe17.py` checks what a checkpoint does to a valid line that is not in canonical form (`results/probe17.txt`).

## 3. Time-box

Half a day.

## 4. Notes

- **2026-12-19. Relate 1.7's interface, read from its source.** The codec trait has `select`, `decode`, `encode` and `check`. A node carries a string key; a relationship carries none, and Relate identifies it by its type and its endpoints' keys. Every open walks the folder (hidden entries skipped), selects the codec's files, and decodes *all* of them; there is no call for one changed file. The sidecar `.relate/` keeps each file's length, CRC and modification time, and the map from keys to Relate's internal ids. Relate writes only the files whose bytes changed. Relate's own example codec (`examples/folder_codec.rs` in the `relate` crate) was the model.
- **2026-12-19. Lock files.** An open leaves `.relate.lock` and `.relate.writer` beside the files, as well as `.relate/`. All three go in `.gitignore`.
- **2026-12-19. A transient open failure.** In the `elements` layout, an open or checkpoint sometimes failed with `io error: No such file or directory (os error 2)`, with no path named, before the codec was called (a trace in `select` never printed). It happened right after a `git commit` in the folder, and the same command succeeded about 2 seconds later. A copy of the folder opened at once. Turning off git's automatic garbage collection did not change it, and Relate does not walk `.git`. The cause was not found in the time box. The harness retries such a failure every 0.25 s for up to 10 s and records how long it waited. At 100,000 elements it happened once in each full run, and cleared after 6.7 s and 0.43 s.
- **2026-12-19. A slow encode was the spike's own.** The first full run gave 8 s checkpoints in the `elements` layout. The trace showed 5.9 s of it in the codec's encode, which compared every written path against every file. With a hash set, encode took 0.1 s and the checkpoint 2.5 s. The results are from the corrected codec.
- **2026-12-19. Query q2 found nothing.** The node chosen for the two-hop query has no two-hop neighbours in this random graph, so q2 returns 0. Its time is still the cost of finding a node by a property with no index and expanding it.

## 5. Findings

### 5.1 Opening and querying at 100,000 elements

| Layout | Files | Open, no sidecar | Open, sidecar | Open after an outside edit | Two-hop query | Group by city |
| --- | --- | --- | --- | --- | --- | --- |
| one file | 1 | 1.23 s | 1.24 s | 1.25 s | 9 ms | 1 ms |
| 64 partition files | 64 | 1.24 s | 1.25 s | 1.27 s | 9 ms | 1 ms |
| one file per element | 100,000 | 3.23 s | 3.25 s | 3.41 s | 9 ms | 1 ms |
| baseline: `relate_gram::load` into `:memory:` | 1 | 2.42 s | | | 10 ms | 1 ms |
| baseline: Relate's own store, loaded once | | | 0.19 s | | 10 ms | 1 ms |

- **Relate queried the gram files directly, with no import step.** Every layout answered every query with the right counts.
- **An open costs 1.2 s at 100,000 elements**, half the time of `relate_gram::load`, which builds the graph through Cypher. Relate's own store opens in 0.19 s, so the files cost about a second per open.
- **The sidecar does not make an open faster.** Every open reads and decodes every file. It only keeps Relate's internal ids stable across opens.
- **Reflecting a one-file change costs a full open.** An outside edit was seen at the next open, in 1.25 s, the same as any other open. There is no reload of one file.
- **Queries cost the same as in Relate's own store** once the graph is open.
- **Most of an open is reading gram.** Of the 1.23 s, the codec's decode took 0.94 s, of which `gram-frame`'s `lower` took 0.92 s: about 9 µs per element, or 6.6 MB/s. Relate's own share was about 0.3 s.
- **Reading files in parallel would cut that by nine.** `lower` over the 64 partition files, one file per thread on 18 cores, took 0.10 s against 0.92 s for the same text as one file. The relationships' references to nodes in other files would then be joined after reading. That would bring an open of the partition layout to roughly 0.4 s (not built).
- **One file per element costs walking 100,000 files.** It added 2 s to every open and about 2.5 s to every checkpoint, and made a 14.8 MB sidecar (3.7 MB for the other layouts).

### 5.2 Writing back through Cypher

| Layout | Checkpoint, no change | SET one property | CREATE a node and a relationship | DETACH DELETE a node |
| --- | --- | --- | --- | --- |
| one file | 0.31 s; no file changed | 0.33 s; +1 −1 | 0.33 s; +2 | 0.34 s; −1 |
| 64 partition files | 0.31 s; no file changed | 0.33 s; +1 −1 | 0.34 s; +1, and a new `new.gram` | 0.33 s; −1 |
| one file per element | 2.94 s; no file changed | 2.81 s; +1 −1 | 2.76 s; +1, and a new `new.gram` | 2.55 s; −1 |

- **A Cypher write became a diff as small as the edit.** One property changed one line; a deleted node removed its line.
- **On canonical files, an open and a checkpoint with no change left every file byte for byte** (rubric R8).
- **A line that is valid but not canonical is rewritten by the next checkpoint**, with or without a Cypher write (`results/probe17.txt`). A hand-written node with its record keys in another order came back sorted, so a Cypher edit to one node carried a reformatting of another into the same diff. Relate hands the codec the whole graph at every checkpoint, and this codec renders every element.
- **New elements go where the codec puts them.** A new relationship went beside its start node. A new node went to the folder's only file, or to `new.gram`, since Relate's interface gives a new node no file. A partition-aware codec could compute the partition from the key instead.
- **New nodes get keys from Relate's internal ids** (`new_50001`). Two clones opened from the same commit allocate the same internal ids, so two branches that each create a node through Cypher would both write `new_50001`: the sequential-identifier collision SPIKE-013 measured (by inspection, not run). The codec mints the key, so it can mint a random or writer-prefixed one instead.
- **A relationship created through Cypher has no identifier** (`(p000001)-[:KNOWS {since: 2026}]->(new_50001)`), which SPIKE-013 found doubled under union merges.

### 5.3 git

- **A plain git merge was seen at the next open.** Two branches each changed one node's line; git merged them cleanly, and the next open read both values.
- **A fresh clone, with no sidecar, opened correctly** in 1.23 s, with the right counts and a clean `git status`. Here the host names the codec. A store can also name it in a committed `relate.yaml`, so that Relate's command-line tool finds it; that path needs Relate 1.7's command-line tool and was not tested (the installed one is 1.6).
- **Relate leaves three entries beside the files**: `.relate/`, `.relate.lock` and `.relate.writer`. All three belong in `.gitignore`.
- **A transient open failure** (section 4): `No such file or directory`, with no path named, before the codec was called, right after a `git commit` in a folder of 100,000 files. Retried, it cleared after 0.4 to 7 seconds. The cause was not found.

### 5.4 Scores

| Rubric row | Score | Why |
| --- | --- | --- |
| R11 Query from files | 2 | Relate queries the files with no import step, at 1.2 s per open at 100,000 elements, and sees any outside change at the next open. It needs the codec, and there is no reload of one changed file. |
| R8 Canonical stability | 2 | No change and a one-property edit give identical bytes and a one-line diff, as long as the files are already canonical. A non-canonical line is rewritten by the next checkpoint. |

## 6. Conclusion

**A gram folder codec meets goal G8 at the target size.** Relate 1.7 opened 100,000 elements of gram in 1.2 s, answered queries as fast as from its own store, wrote Cypher edits back as one-line diffs, and saw outside edits and git merges at the next open. A fresh clone opened with no extra step. The codec is about 300 lines, and its interface is public.

**What it costs, and what would improve it:**
- **An open reads every file every time.** At 1.2 s per invocation, that is fine for a command-line tool or an agent's query, and slow for an editor reacting to every keystroke. Two ways to do better:
  - **in the codec**: read partition files in parallel (0.10 s for reading instead of 0.92 s);
  - **in Relate**: decode only the files whose length, CRC or time changed, which the sidecar already records, and replace only their elements.
- **One file per element is the slow layout for querying**: 2 s more per open and per checkpoint, and four times the sidecar. Partition files cost nothing over one file. This weighs against element files from SPIKE-011 and SPIKE-012 when querying matters, and for partition files from SPIKE-013.
- **The codec decides the canonical form**, because Relate hands it the whole graph at every checkpoint. Either the files are kept canonical (by `relate-gram normalize`, or a check in CI), or the codec keeps the original text of every element that did not change. The second is better for hand editing, and needs no change to Relate.
- **Identity for elements created through Cypher is the codec's job.** It should mint unique keys for new nodes and identifiers for new relationships, for the same reasons SPIKE-013 gave for export.

**Requests and follow-ups this adds** (recorded in the note's section 4.10):
- Relate:
  - **Reload only the files that changed**: let a codec decode one file and replace its elements, using the stats the sidecar already keeps. *Measured why: SPIKE-017, a one-file change costs a full open.*
  - **Name the path in an I/O error at open and checkpoint**, and find the transient `No such file or directory` seen after a `git commit`. *Measured: SPIKE-017, section 4.*
  - **Keep the lock files inside `.relate/`**, so that one ignore entry covers Relate's state. *Measured: SPIKE-017.*
- relate-gram:
  - **A gram folder codec**, shipped with relate-gram for hosts that link it and as a `relate-codec/1` program for Relate's command-line tool. It should read partition files in parallel, keep the text of unchanged elements, put new nodes in their partition, and mint unique keys and relationship identifiers. *Measured: SPIKE-017.*
- gram notation: none.

Text for RFC-009 when it is next revised:

> Measured at 100,000 elements (SPIKE-017): a gram folder codec for Relate 1.7, about 300 lines against Relate's public interface, lets Relate query the files with no import step. An open took 1.2 s in one file or 64 partition files (3.2 s with one file per element), queries then ran as fast as from Relate's own store, a Cypher edit came back as a one-line diff, and outside edits, git merges and fresh clones were all seen at the next open. Every open reads every file; reading gram was three quarters of it, and reading partition files in parallel cut that ninefold. A change to one file costs a full open until Relate can reload one file.

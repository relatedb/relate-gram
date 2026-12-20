---
id: SPIKE-016
title: Opaque Values - Inline Vectors against Vectors Beside the Files
status: done
rfcs: [RFC-009]
created: 2026-12-19
---

# SPIKE-016: Opaque Values: Inline Vectors against Vectors Beside the Files

## 1. Question

gram carries float vectors with the `embedding` tag (ADR-014). The value is base64 of a SafeTensors buffer, so a 384-dimension `F32` vector is one token of 2,156 characters. A vector is the clearest example of an *opaque value*: large, written by a tool, never read or edited by hand.

The design note (its section 1.8) lists what opaque values cost the files:
- size;
- diff noise;
- conflicts between re-embeddings;
- vectors silently stale after a hand edit;
- noise in line tools;
- the need to write floats exactly.

It also lists mitigations to try:
- a line-width limit that gives the vector a line of its own;
- opaque values last;
- provenance (the model and a hash of the source text) beside the vector;
- a merge rule for vectors;
- vectors kept beside the files.

The question is which of these keep vectors in plain git without false conflicts or silent staleness, and what each costs. The note's scenario series F is the test, with rubric rows R1 (false conflicts), R2 (silent damage) and R13 (size in git), plus R4 (line tools) and R7 (diff locality). It answers the part of RFC-009 that concerns opaque values, and the formatter request left pending in the note's section 4.12.

## 2. Method

**Data.** `harness/run16.py` makes 1,000 documents, each with an identifier, a name, an eight-word text, and a vector computed from the text by a *model*. The model is a stand-in: a seeded random vector from a hash of the model's name and the text. That makes it deterministic and instant, so freshness can be checked exactly. Vectors are real `embedding` values: 384 dimensions of `F32`, and 1,536 for the size check.

**Seven layouts:**

| Layout | What it is |
| --- | --- |
| `line` | One element per line, sorted, the vector last. Provenance properties before it: `vec_model: m1, vec_src: "3f7c9c41"` (the first 8 hex digits of the SHA-1 of the text). |
| `line-bare` | The same without provenance. |
| `line+driver` | `line` with SPIKE-014's merge driver installed. A three-line wrapper (`driver16.py`) writes `embedding` values back as they were read. |
| `wrapped` | A line-width limit of 100. A property that would pass it goes on its own indented line, so the vector is always a line of its own after the readable part. |
| `element-files` | One file per element, one property per line, a blank line between properties (SPIKE-011's best merge layout), the vector last. |
| `vector-graph` | Documents without vectors in one file. Vectors in another, as `(v.n00001:Embedding {model: m1, src: "…", vec: embedding`…`})-[:EMBEDS]->(n00001)`. |
| `cache` | No vectors in git. A one-line declaration, `(index.docs:VectorIndex {label: Doc, property: text, model: m1, dim: 384})`, names the model. Vectors are computed on read into an ignored `.vectors/` cache keyed by model and source hash. This is the project owner's view of embeddings as an index (1.8), turned into a layout. |

**Scenarios.** Series F of the note, plus two:

| # | Branch A | Branch B | Expected |
| --- | --- | --- | --- |
| F1 | recompute every vector with model m2 | edit the text of 10 documents by hand, as `sed` would; vectors untouched | clean; the 10 vectors recomputed or found stale |
| F1t | as F1 | edit the 10 texts through a tool that re-embeds them, with m1 | clean; the 10 recomputed, or a recorded inconsistency |
| F2 | recompute every vector with m2 | recompute every vector with m3 | a conflict, or a recorded choice of one model |
| F3 | edit one document's text by hand | nothing | the stale vector is detectable |
| F4 | recompute every vector with m2 | add 10 documents embedded with m1 | clean; the 10 new vectors recomputed or found to use the wrong model |

Each merged result is checked with `relate-gram check`, then read back. Every vector is classed as one of three:
- **fresh:** the declared model's vector of the current text;
- **stale:** computed from other text;
- **mixed:** another model's vector of the current text.

A stale or mixed vector is **detected** when its provenance shows it: the source hash differs from the text's, or the model differs from the declared one.

**Per layout, without merging, it also measured:**
- bytes and lines;
- the git pack size after the base and after one re-embedding (`git gc --aggressive`);
- the diff of the 10 hand edits;
- how many lines `grep` matches, on average, for a three-letter token that appears nowhere in the readable text;
- whether `relate-gram normalize` gives back every vector byte for byte.

To reproduce, from `harness/`:

```
python3 run16.py ../../../../target/release/relate-gram WORKDIR 1000 384
python3 run16.py ../../../../target/release/relate-gram WORKDIR-1536 1000 1536 line,cache
python3 report16.py WORKDIR > ../results/report.md
```

## 3. Time-box

One working session: the harness, the driver wrapper, two runs, and this write-up.

## 4. Notes

- **2026-12-19, gram's vectors are base64, not lists of numbers.** The note's 1.8 estimated about 18 KB for a 1,536-dimension vector written as text. As an `embedding` value it is 8,455 bytes, and 2,156 bytes at 384 dimensions. The "exact text" drawback does not arise: SafeTensors bytes have one encoding, and `relate-gram normalize` gave back all 1,000 vectors identical.
- **2026-12-19, the driver at first fell back to git's line merge.** The harness rewrote every tracked file, and deleted `.gitattributes` with them. Keeping `.gitattributes` out of the rewrite fixed it.
- **2026-12-19, one run failed in git** ("unable to create temporary file") while a second run was writing at the same time. That layout was rerun alone, with the same result for every other scenario.
- **2026-12-19, the model is simulated.** Recomputation is instant here. With a real model, the cache layout's recomputations (1,000 per model change) cost model time, not git size. That cost is not measured.

## 5. Findings

### 5.1 Merges

| Layout | F1: re-embed and hand edits | F1t: re-embed and tool edits | F2: two re-embeddings | F3: one hand edit | F4: re-embed and new documents |
| --- | --- | --- | --- | --- | --- |
| line | conflict, 2,000 lines | conflict, 2,000 lines | conflict, 2,000 lines | clean, stale detected | conflict, 2,010 lines |
| line-bare | conflict, 2,000 lines | conflict, 2,000 lines | conflict, 2,000 lines | **clean, stale silent** | conflict, 2,010 lines |
| line+driver | clean, 10 stale detected | conflict, 20 lines | conflict, 2,000 lines | clean, stale detected | clean, 10 mixed detected |
| wrapped | conflict, 58 lines | conflict, 98 lines | conflict, 8,704 lines | clean, stale detected | conflict, 42 lines |
| element-files | clean, 10 stale detected | conflict, 10 files | conflict, 1,000 files | clean, stale detected | clean, 10 mixed detected |
| vector-graph | clean, 10 stale detected | conflict, 2,000 lines | conflict, 2,000 lines | clean, stale detected | conflict, 2,010 lines |
| **cache** | **clean and fresh** | **clean and fresh** | **conflict, 2 lines** | **clean and fresh** | **clean and fresh** |

- **Inline vectors in one file conflict on every re-embedding.** A re-embedding changes every line, so any other change anywhere meets it: 1,000 conflicts in F1, F2 and F4. The hand edits of F1 are independent changes, so these are false conflicts.
- **A line-width limit does not help.** Moving the vector to its own line removed most of the conflict text. But the provenance, on the readable line beside the text, changes with every re-embedding, so F1 still conflicted on the 10 edited documents. Even without provenance, the vector line would sit next to the text line, and git conflicts on adjacent changes (not run).
- **Separating the vector from the text removes the false conflicts.** Element files with a blank line between properties, the merge driver, and a vector graph all merged F1 cleanly.
- **Provenance is what makes a clean merge safe.** After F1 the 10 edited documents kept vectors of their old text. Every layout with provenance reported all 10 as stale. Without provenance (`line-bare`, F3), one hand edit left a stale vector that nothing could detect. F4 is the same hazard in another form: 10 new documents embedded with the old model, all reported by their `vec_model`.
- **Two re-embeddings are a conflict on every vector**, 2,000 to 10,000 lines in every layout that stores vectors. Each conflict is a pair of opaque strings, a choice nobody can make by reading them.
- **A cache keyed by model and source text has none of these problems.**
  - Every vector was fresh after every merge.
  - The only conflict was F2's, two lines, `model: m2` against `model: m3`. That is the decision a person should actually make.
  - Hand edits cannot make a vector stale, because the cache key is the text.
  - Its cost is recomputation: 1,000 vectors per model change, 1 per hand edit, and every vector in a fresh clone.
- **Tool edits that re-embed (F1t) conflict wherever vectors are stored**, because both sides changed the same vectors. A merge rule that recomputes from the merged text, given the model, would settle them. The cache does that by construction.

### 5.2 Size, diffs and line tools

At 1,000 documents and 384 dimensions:

| Layout | Bytes | Vector share | Pack after base | Pack after one re-embedding | Diff of 10 one-word edits | grep hits per absent token |
| --- | --- | --- | --- | --- | --- | --- |
| line | 2,310,659 | 94% | 1.58 MB | 3.17 MB | 185 KB | 5.2 |
| wrapped | 2,317,365 | 94% | 1.58 MB | 3.17 MB | 47 KB | 5.2 |
| element-files | 2,329,659 | 93% | 1.83 MB | 5.49 MB | 3 KB | 5.2 |
| vector-graph | 2,344,659 | 92% | 1.57 MB | 3.13 MB | 9 KB | 5.2 |
| cache | 101,544 | 0% | 0.02 MB | 0.02 MB | 9 KB | 0 |

- **The files are almost all vector.** Vectors are 92 to 95% of the bytes at 384 dimensions, and 98% at 1,536. The text of 1,000 documents is 100 KB.
- **git barely compresses them, and every re-embedding adds the whole set again.** The pack holds 68% of the vector bytes. One re-embedding doubles it in a single file, and triples it with one file per element (1.83 MB to 5.49 MB). At the target size of 100,000 elements, that is about 158 MB per re-embedding at 384 dimensions and about 620 MB at 1,536.
- **Diffs carry the vectors.** Ten one-word edits made a 185 KB diff in the line layout, because each changed line is the whole element and its context lines are other elements. One file per element brought it to 3 KB.
- **`grep` finds words inside vectors.** A three-letter token absent from every text matched 5.2 lines on average at 384 dimensions, and 20.2 at 1,536. Only the cache had none.
- **Vectors are stable.** `relate-gram normalize` gave back every vector byte for byte, so canonical output never shows an unchanged vector as a change.

## 6. Conclusion

**Where vectors must be stored in the files** (the only copy, as with graph embeddings learned from structure, or output of a pipeline that cannot be rerun):
- **Keep them with provenance**, the model and a hash of the source text, so that a check can report stale and mixed vectors. Without provenance, a hand edit leaves a vector silently wrong.
- **Keep them out of the line that holds the readable properties.** A file per element with blank lines, a separate vector graph, or the merge driver all merged independent edits. A line-width limit alone did not.
- **Expect each re-embedding to add the whole vector set to the repository, and to conflict with any other re-embedding.**

**Where vectors are computed from the element's own properties** (most embeddings), **the measurements support the project owner's view.**
- Treat them as an index. Declare the source property and the model in the files, and keep the vectors in a cache keyed by model and source text.
- It was the only layout here with no false conflicts and no stale vectors. Its one conflict is the choice of model, in two readable lines.
- It keeps the repository at the size of the text.
- It costs recomputation, which is model time, not anything git sees.

**For the canonical formatter** (the note's request, pending this spike), a line-width rule does nothing for vectors: no width holds one. What matters is that opaque values come last and stay off the readable line. The rule can be simpler than planned: opaque values on their own line, everything else on one line.

**Requests and follow-ups this adds** (recorded in the note's section 4.12):
- Relate:
  - **Embeddings declared as an index**: a source property and a model in the schema, vectors computed and cached outside the data, used through a similarity predicate. *Measured why: SPIKE-016, the cache layout.*
- relate-gram:
  - **A provenance convention for stored vectors** (the model and a hash of the source text), and a check that reports stale vectors and vectors of another model. *Measured: SPIKE-016, F1, F3, F4.*
  - **An export option that leaves vectors out of the element**: either dropped in favour of a declaration, or written to a vector graph of their own. *Measured: SPIKE-016.*
  - **A merge rule for vectors in the driver**: recompute from the merged text when the model is available, otherwise report the vector as stale rather than conflict on it. *Measured: SPIKE-016, F1t.*
- gram notation: none. The `embedding` tag is byte-stable, and its round trip was exact.

Text for RFC-009 when it is next revised:

> Measured on 1,000 documents with 384-dimension vectors (SPIKE-016): inline vectors make up over 90% of the files and nearly all of the repository's growth, each re-embedding adding the whole set again; in one file, a re-embedding conflicts with every other change. Keeping the vector off the readable line (a file per element, a vector graph, or the merge driver) removes the false conflicts, and provenance (the model and a hash of the source text) is what makes those clean merges safe, by reporting stale vectors. Declaring embeddings as an index, with vectors cached outside git by model and source text, was the only layout with no false conflicts and no stale vectors; its one conflict was the choice of model.

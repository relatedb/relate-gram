---
id: SPIKE-013
title: Identity Schemes under Concurrent Creation and Renaming
status: done
rfcs: [RFC-009]
created: 2026-12-19
---

# SPIKE-013: Identity Schemes under Concurrent Creation and Renaming

## 1. Question

Every element in a gram file has an identifier, and a relationship names its ends by their identifiers. When two branches create elements at the same time, or one renames what the other uses, the identifiers decide whether the merge is right.

This spike compares ways of choosing identifiers under the merge setups that SPIKE-012 found best:
- *written*: readable, picked by a person;
- *key*: derived from a property such as the name, as the markdown vault does;
- *content hash*;
- *random*;
- *time-ordered*;
- *writer-prefixed*: flat, one prefix per writer, from a central allocator or chosen locally;
- *hierarchical prefixes*: a writer delegates sub-prefixes under its own, as H3 cells or CIDR blocks nest;
- today's *sequential* `n0…`.

The prefix schemes divide the identifier space among writers. That makes a further layout possible: one file per partition, so that each writer only ever adds to its own files.

It gives evidence for RFC-009 open question 7.1 (what counts as the same element across branches) and the concurrent-identity row of the rubric (R9), and it returns to scenario series C of the design note with the identifier as the variable.

## 2. Method

The harness (`harness/run13.py`) reuses SPIKE-012's merge setups, check and readers, and SPIKE-011's layout writer.

**Scenarios over handles.** Each scenario is written once, over *handles*: names that exist only in the harness. A scheme turns a handle into a gram identifier when the entity is created, on the branch that creates it, with that branch's own state. So the same scenario produces different files under each scheme, and a scheme that needs coordination meets the lack of it.

The base graph is two people, one project and two `WORKS_ON` relationships.

| Scenario | Branch a | Branch b | Right result |
| --- | --- | --- | --- |
| I1 | creates Dee | creates Eve | both |
| I2 | creates Lovelace, London | creates Lovelace, London | one or two nodes |
| I3 | creates Sam, Oslo | creates Sam, Lima (another person) | two nodes |
| I4 | adds `ada KNOWS bob {since: 2020}` | adds `ada KNOWS bob {since: 2024}` | two relationships |
| I5 | adds `ada KNOWS bob` | adds `ada KNOWS bob` | one or two relationships |
| I6 | creates 10 people, each `KNOWS` ada | creates 10 people, each `KNOWS` bob | all |
| I7 | changes Ada's name to Lovelace | sets Ada's city | both changes on one node |
| I8 | changes Ada's name to Lovelace | creates Dee, who `KNOWS` Ada | the relationship reaches the renamed node |
| I9 | splits its work between sub-agents a1 and a2, each creating 4 people who `KNOWS` Ada, and merges them back | the same with b1 and b2, around Bob | all 16 people |

I9 is a nested split. Each sub-agent branches from its writer's branch and merges back into it, one after the other. Then b merges into a. A sub-agent starts from its writer's identifier state, as a delegated agent would.

The merged graph is compared by meaning: identifiers and `id` properties are ignored. Nodes are compared by labels and properties, relationships by type, ends and properties. "dedup" marks I2 or I5 merged into one element.

**Schemes.**

| Scheme | Node identifier | Relationship identifier | On a name change |
| --- | --- | --- | --- |
| sequential | `n0, n1, …`: one counter, continued on each branch (relate-gram export today) | `r0, r1, …` | kept |
| written | the name, lowercased, chosen once | none (written anonymously) | kept |
| key-name | the name, lowercased | `src_type_dst` | renamed with the name |
| key-name+alias | as key-name, and a rename leaves `(ada:Moved {to: lovelace})`; references to `ada` are resolved to `lovelace` before loading, and an alias beside a definition of the same identifier is an error | as key-name | renamed, with an alias |
| content-hash | a hash of labels and properties at creation (12 hex digits) | a hash of ends, type and properties | kept |
| random | 12 random hex digits | the same | kept |
| time-ordered | a creation-time prefix and a random suffix, as ULID and UUIDv7 do; the branches' clocks interleave | the same | kept |
| writer-prefixed | a counter under one letter per writer, handed out by a central allocator: `m1` for the base, `a1` and `b1` for the branches, `c1` to `f1` for the sub-agents | `mr1`, `ar1`, … | kept |
| writer-prefixed-local | as writer-prefixed, but each writer names its own sub-agents' letters from what it can see, so a and b both choose `c` and `d` | as writer-prefixed | kept |
| hier-prefix | a counter under a hierarchical prefix: the base is `p0`, the writers `p1` and `p2`, their sub-agents `p1_1`, `p1_2`, `p2_1`, `p2_2`; so `p1_2_7` is the 7th element of a's second sub-agent | the same counter | kept |

**Merge setups**, all read with SPIKE-012's strict check (a node referenced but never defined is an error):

| Setup | Files | Merge | Tombstones |
| --- | --- | --- | --- |
| elements | one file per element, one property per line, sorted keys | plain git | for deletions |
| line | one file, one element per line, by identifier | plain git | none |
| union | one file, one element per line, by identifier | `merge=union` | for deletions and renames |
| partition | one file per partition (the identifier without its final counter, such as `parts/p1_2.gram`), one element per line | plain git | none |
| partition-props | as partition, with one property per line, sorted keys and blank lines between properties | plain git | none |

The two partition setups run only for the three prefix schemes; elsewhere an identifier names no partition. An element stays in its creator's file, and any writer may edit it there.

Ten schemes, three or five setups each, nine scenarios. To reproduce, from `harness/`:

```
python3 run13.py ../../../../target/release/gramtool ../../../../target/release/relate-gram WORKDIR [SCHEME,...] [SCENARIO,...]
python3 report13.py WORKDIR > ../results/report.md
```

## 3. Time-box

One working session: scheme and scenario design, the harness, two rounds of runs, and this write-up. The hierarchical-prefix variant, at the project owner's request, took a second, shorter session.

## 4. Notes

- **2026-12-19, I5 is ambiguous.** Two branches that each add `ada KNOWS bob` with no properties have probably recorded one fact twice. Merging them into one relationship is accepted, as for I2. I4, where the properties differ, is the true parallel case.
- **2026-12-19, an alias beside a definition.** The first alias reader resolved `(ada:Moved {to: lovelace})` and ignored a definition of `ada` that the other branch had edited. The merge then had both Lovelace and the old Ada (I7, union). An alias and a definition of one identifier are now an error, as a tombstone and a definition are.
- **2026-12-19, union duplicates unchanged lines.** In I6 under union, the base relationships appeared twice after the merge. git joins two conflicting hunks into one conflict region when few unchanged lines separate them. Union then keeps both sides of the whole region, including the unchanged lines between. Here the hunks were the new nodes and the new relationships, separated by the two base relationships. When the duplicated lines have identifiers, the one-definition rule reports them. When a relationship is anonymous (the written scheme), nothing does, and the graph gains a relationship silently.
- **2026-12-19, hierarchical prefixes.** The project owner asked whether any scheme partitions the identifier space so that branches and writers can be given segments of a hierarchy, as H3's nested cells allow. Only the flat writer prefix did, and only with someone handing out the letters. The variant adds:
  - hierarchical prefixes;
  - flat prefixes chosen without an allocator;
  - one file per partition;
  - I9, a nested split, which is where the two allocations differ. With a central allocator, flat letters behave exactly like a hierarchy; the difference is who allocates.
- **2026-12-19, an edit in a partition file.** With one element per line, the partition setup conflicted on I7 (two edits to Ada, in the base's file). That is SPIKE-011's adjacency problem, not identity, so a partition setup with property lines was added. It merged I7.

## 5. Findings

### 5.1 Merged right, out of 9

"Merged right" counts clean and correct merges, including accepted deduplication in I2 and I5. The identifiers shown are for ada, relate, one relationship, and a sub-agent's first node:

| Scheme | Identifiers | elements | line | union | partition | partition-props | Silent damage |
| --- | --- | --- | --- | --- | --- | --- | --- |
| sequential | `n0`, `n2`, `r0`, `n3` | 4 | 3 | 3 | – | – | – |
| written | `ada`, `relate`, anonymous, `a1_00` | 7 | 3 | 5 | – | – | I6 (union) |
| key-name | `ada`, `relate`, `ada_works_on_relate`, `a1_00` | 5 | 3 | 4 | – | – | – |
| key-name+alias | as key-name | 6 | 4 | 5 | – | – | – |
| content-hash | `haf296045156e`, …, `h2d1caf62cb80` | 9 | 5 | 5 | – | – | – |
| random | `x8158c6f59b8c`, …, `x173ce3aacd2c` | 9 | 2 | 5 | – | – | – |
| time-ordered | `u00000152a80b`, …, `u0010107dc6b1` | 9 | 1 | 6 | – | – | – |
| writer-prefixed | `m1`, `m3`, `mr1`, `c1` | 9 | 0 | 5 | 8 | 9 | – |
| writer-prefixed-local | as writer-prefixed | 8 | 0 | 5 | 7 | 8 | – |
| hier-prefix | `p0_1`, `p0_3`, `p0_4`, `p1_1_1` | 9 | 1 | 6 | 8 | 9 | – |

In the elements setup:

| Scheme | I1 | I2 | I3 | I4 | I5 | I6 | I7 | I8 | I9 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| sequential | git | dedup | git | git | dedup | git | ok | ok | git |
| written | ok | dedup | git | git | dedup | ok | ok | ok | ok |
| key-name | ok | dedup | git | git | dedup | ok | git | check | ok |
| key-name+alias | ok | dedup | git | git | dedup | ok | git | ok | ok |
| content-hash | ok | dedup | ok | ok | dedup | ok | ok | ok | ok |
| random, time-ordered, writer-prefixed, hier-prefix | ok | ok | ok | ok | ok | ok | ok | ok | ok |
| writer-prefixed-local | ok | ok | ok | ok | ok | ok | ok | ok | git |

I9, the nested split, in every setup:

| Scheme | elements | line | union | partition | partition-props |
| --- | --- | --- | --- | --- | --- |
| sequential | git (a2 into a) | git (a2 into a) | check | – | – |
| written, key-name, key-name+alias | ok | git (a2 into a) | check | – | – |
| content-hash, random, time-ordered | ok | git (a2 into a) | check | – | – |
| writer-prefixed, hier-prefix | ok | git (a2 into a) | check | ok | ok |
| writer-prefixed-local | git (b into a) | git (a2 into a) | check | git (b into a) | git (b into a) |

`results/report.md` has every grid and every failure's detail.

### 5.2 What decides the outcome

**With one file per element, any identifier minted without coordination merges everything.** Random, time-ordered and writer-prefixed identifiers merged all eight scenarios, and content hashes did too, deduplicating I2 and I5. Each new element is a new file, so where an identifier sorts does not matter.

**In one file, the identifier also decides where new elements go, and that dominates.**
- Time-ordered identifiers put every new element at the end, and writer-prefixed ones put each branch's together, so the two branches insert at the same point. Plain git conflicted on 7 and 8 of 8.
- Random identifiers scatter new elements, so they collide less often but land next to other edits.
- Union keeps both sides' insertions, which lifts every unique scheme to 5 or 6. Every failure there was a reported duplicate, never silent.

**Sequential identifiers collide on every concurrent creation.** Both branches mint `n3` (I1, I3, I6) or `r2` (I4), in every setup. The collision is always loud (a git conflict or a second definition), except when both branches happen to create identical content (I2, I5).

**Identifiers derived from data treat equal data as one element.**
- Two branches creating the same person (I2), or the same relationship with no properties (I5), merge into one. The design note's survey predicted this.
- Two different people with the same name (I3), or two relationships between the same nodes (I4), collide. The collision is loud: a git conflict, or a second definition under union.
- A content hash keys on all properties, so it keeps Sam of Oslo apart from Sam of Lima. It would merge two different people whose properties are all equal, and silently.

**Renaming through the identifier breaks references made elsewhere, and an alias repairs them.**
- With key-name identifiers, I8 (a rename against a new relationship to the old name) leaves a reference to an identifier nobody defines. The strict check catches it.
- With an alias record left at the old name, the reference resolves and the merge is right. The alias costs the rename detection of SPIKE-012: the old file is modified, not moved, so I7 conflicts.
- Every scheme that keeps the identifier when the name changes merged I7 and I8 in the elements setup. The name is just a property.

**Anonymous relationships are a hazard.** They cannot be told apart from a duplicate, which is how union's repeated lines (Notes) became silent damage under the written scheme. In one file per element they need a file name: the harness named them by their ends and type, so two parallel relationships collided (written, I4).

### 5.3 Partitioning the identifier space

**A partition by writer gives a layout in which creation never conflicts, in few files.**
- With one file per partition and one property per line, both prefix schemes merged all nine scenarios, I9 included.
- I9 left 5 files under hierarchical prefixes (`p0`, `p1_1`, `p1_2`, `p2_1`, `p2_2`). One file per element would have needed 37. Each writer only added lines to its own files.
- The base's elements stay in the base's file, and writers edit them there. So edits to shared elements still meet in one file, and need property lines to stay apart (I7).

**The allocation, not the prefix, decides whether a nested split is safe.**
- With a central allocator, flat letters and hierarchical prefixes gave identical results in every setup.
- Without one, the two writers each named their sub-agents `c` and `d`. Their subtrees merged cleanly on their own, and collided only when b merged into a (I9): `c1` was minted twice, in every setup.
- Hierarchical prefixes need no allocator: `p1_1` and `p2_1` cannot collide, because each writer delegates only under its own prefix. This is the property the question asked about, and the only scheme here that has it.

**What the partition does not give.**
- **Ownership.** The partition says who minted an element, not who may edit it. In the partition setup, an element is edited in its creator's file by anyone.
- **Meaning.** `p1_2_7` names a writer and a counter. It is as unreadable as a random identifier, though shorter, and it records provenance as a side effect.
- **Length.** It grows with the depth of delegation: each level adds a segment.
- **Help for a single file.** Every scheme conflicted on I9 in one file. Union failed the check there too, by repeating unchanged lines when the sub-agents' insertions came close together (Notes).

### 5.4 Costs

- **Readability.** Random, hashed and time-ordered identifiers are 13 characters that a reader cannot interpret. A person writing `(x8158c6f59b8c)-[:KNOWS]->(x08f5edfd14a5)` has to look the identifiers up. Writer-prefixed identifiers are short but say nothing about the element. Written identifiers are the only readable ones, and the only ones a person can type from memory.
- **Length against collisions.** Random identifiers collide by chance. Among 100,000 identifiers the chance of at least one collision is about 0.69 with 32 bits (8 hex digits), 1.8 × 10⁻⁵ with 48 bits (12 digits, used here), and 2.7 × 10⁻¹⁰ with 64 bits. A collision is a second definition, so the check catches it, but someone must then resolve it.
- **Coordination.** Flat writer prefixes need every writer to have a distinct prefix. That is easy for a few named agents, and needs an allocator for a swarm; without one, a nested split collided (I9). Hierarchical prefixes move the allocation to whoever delegates, at the cost of longer identifiers.
- **A content hash records only how the element was created.** After an edit it no longer matches the content, and recomputing it would change the identifier and break every reference. In practice it is a random identifier that also deduplicates identical concurrent creations.
- **File names.** Hex and lowercase slugs are safe on case-insensitive file systems. Written identifiers keep their case, so `Ada` and `ada` would share a file on macOS (SPIKE-011).

## 6. Conclusion

**Evidence for RFC-009 7.1.** The same element across branches is the element with the same identifier. Which identifier a writer mints decides most of what plain git can merge:
- **Minted unique identifiers merge every concurrent creation.** Random, time-ordered and writer-prefixed identifiers did, given one file per element. A content hash did too, and also deduplicates identical concurrent creations, which is right for I2 and I5 but risky for distinct elements with equal data.
- **The identifier should not change when the data changes.** Renames through a key break references from other branches. An alias record repairs that, at the cost of git's rename detection. A name kept as a property costs nothing.
- **Readable written identifiers are fine where people write.** They collide on homonyms, but always loudly. They are the only identifiers people can read and type.
- **Sequential identifiers do not belong in files that branch.** relate-gram's export generates them for elements without an `@id` today.
- **Every relationship needs an identifier.** Without one, a duplicate cannot be detected and a file cannot be named.
- **Hierarchical prefixes partition the identifier space without coordination.** Combined with one file per partition, they merged every scenario, including a nested split, in five files instead of thirty-seven. Flat prefixes did as well only with a central allocator.

**What this means for the candidate directions.**
- Identity and layout are not independent. With one file per element, the choice of scheme is free for merging and can be made for readability. In one file, the scheme also decides where insertions land, and no scheme makes that safe: unique identifiers move the conflicts around, and union turns them into reported duplicates.
- Partitioning is a third layout between one file and one file per element: few files, and no conflicts on creation, provided the files follow the identifier's partition. It fits swarms, where work is split and joined along a tree. Whether it holds at N = 32, 1,000 and 10,000 writers is for SPIKE-018.
- A mixed policy fits the users: readable written identifiers where people write by hand, minted unique identifiers where tools and agents create in bulk. Both follow the one-definition rule, and the strict check catches any collision. A readable prefix with a short random suffix (`ada_x8f3`, as Beads and `tbd` do) is a candidate middle ground. It is not measured here.

**Requests and follow-ups this adds** (recorded in the note's section 4.10):
- relate-gram: **export should mint unique identifiers, not `n0…`/`r0…`**, for elements without an `@id`, and give every relationship one. *Measured: SPIKE-013, I1, I3, I4, I6.*
- Relate: **mint an `@id` when an element is created**, as an option (for example a UUIDv7), so that every element made through Cypher has a stable unique identifier before it is ever exported. *Pending a choice of scheme; the spike measured why.*
- relate-gram: **a partition-aware layout**, writing one file per identifier partition, if hierarchical prefixes are chosen; and a way to delegate a prefix to a sub-agent. *Measured: SPIKE-013, I9.*
- gram notation and relate-gram: **a rename record** (an alias from an old identifier to a new one) if identifiers derived from data are kept. *Measured as a convention: SPIKE-013, I8.*

Text for RFC-009 when it is next revised:

> Measured on nine concurrent-creation, rename and nested-split scenarios (SPIKE-013): with one file per element, any identifier minted without coordination (random, time-ordered, hierarchically prefixed, or a hash of the creation content) merged all nine under plain git, and flat writer prefixes did so only with a central allocator. Hierarchical prefixes with one file per partition also merged all nine, in a handful of files, while today's sequential identifiers collided on every concurrent creation and name-derived keys broke references to a renamed element unless an alias was recorded. In a single file the identifier also decides where new elements land, and no scheme avoided conflicts there. Anonymous relationships let a duplicated line through silently under union merging.

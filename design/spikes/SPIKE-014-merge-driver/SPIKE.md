---
id: SPIKE-014
title: A gram Merge Driver with the Merge Base
status: done
rfcs: [RFC-009]
created: 2026-12-19
---

# SPIKE-014: A gram Merge Driver with the Merge Base

## 1. Question

git lets a repository name a program to merge files of one kind: a *merge driver*. A line in `.gitattributes` (`*.gram merge=gram`) says which files use it. The command itself lives in each clone's git configuration. git gives the driver the merge base and both sides, and takes its exit status as "merged" or "conflicted". A clone without the command falls back to the ordinary line merge, so a driver is an upgrade, never a requirement.

The question has three parts:
- how much a driver that reads gram (merging by element and by property, with the base) improves on plain git;
- whether it makes a single gram file viable;
- what it cannot do.

It also settles the design note's tension between relate-gram's one-definition rule and merging by property (its section 3.7). The note asked whether full definitions plus a driver suffice, or whether gram needs sparse statements. This gives evidence for RFC-009 open questions 7.6 and 7.7, and the rubric rows for false conflicts, silent damage, conflict legibility and tooling as an upgrade (R1, R2, R3, R12).

## 2. Method

**The driver** (`harness/driver.py`, Python) reads the base, ours and theirs with SPIKE-010's line parser. A multi-line element is first joined into one line. The driver keys elements by identifier and merges each one three ways:

| Element state | Result |
| --- | --- |
| changed on one side only | that side |
| added on one side | kept |
| added on both sides, the same | kept once |
| added on both, different | merged field by field from an empty base |
| deleted on one side, untouched on the other | deleted |
| deleted on one side, changed on the other | conflict |
| changed on both sides | merged field by field |

The fields are merged like this:
- a node's labels as a set;
- each property on its own;
- a relationship's type, source and target each as one value;
- anonymous relationships as a multiset of whole relationships;
- a field changed differently on both sides is a conflict.

After merging, a relationship whose end node the file defined in the base, and the merge deleted, is a conflict.

**Output.** The driver writes the merged elements in the layout's canonical form, using SPIKE-011's writer. Each conflict is a block in git's marker form, holding only the conflicting element, after a comment that names the field with its base, ours and theirs values:

```
// relate-gram merge conflict: node ada: role: base 'engineer', ours 'lead', theirs 'manager'
<<<<<<< ours
(ada:Person {id: ada, name: Ada, role: lead})
=======
(ada:Person {id: ada, name: Ada, role: manager})
>>>>>>> theirs
```

The driver then exits 1, so git reports the file as conflicted. If a side cannot be read (a hand edit left it invalid), it falls back to git's line merge (`git merge-file`).

**Renames.** Optionally, the driver detects renames as git does for files: a node one side deleted, which reappears on that side under a new identifier. The other side's edits and references then follow it to the new identifier. There are two modes:
- `exact`: the same labels and properties, `id` aside;
- `similar`: at least half of the labels and properties in common, and only one such node.

**Runs.** `harness/run14.py` installs the driver into each test repository (the attribute line and the local configuration) and reuses earlier harnesses:
- **Series A to C** (SPIKE-010's 24 scenarios), plus a new R1, on three layouts from SPIKE-011 and SPIKE-012:
  - `line`: one file, one element per line;
  - `props-lead-sorted`: one file, one property per line;
  - `file-per-element-props`: one file per element.
- **Series I** (SPIKE-013's nine identity scenarios) on the single `line` file, for five identity schemes: sequential, written, key-name, random, hierarchical prefix.

Each runs without the driver, with it, and with each rename mode. Every result is read with SPIKE-012's strict check.

**R1** tests the risk of rename detection. Branch a deletes Ada and creates Eda, a different engineer who shares half of Ada's labels and properties; branch b sets Ada's city. The right result is a conflict.

To reproduce, from `harness/`:

```
python3 run14.py ../../../../target/release/gramtool ../../../../target/release/relate-gram WORKDIR
python3 report14.py WORKDIR > ../results/report.md
```

## 3. Time-box

One working session: the driver, hand tests, the runner, three rounds of runs, a check at scale, and this write-up.

## 4. Notes

- **2026-12-19, Mergiraf.** The note's survey proposed building on Mergiraf, a merge driver driven by tree-sitter grammars. It is not installed here, and its languages are compiled into it, so adding gram means changing its source. It also uses tree-sitter 0.27, and this crate pins 0.25. The spike built the driver on its own reader instead, the note's other option. Every merge rule here (elements as a set keyed by identifier, records as maps, labels as a set) is what Mergiraf would also need declared for gram.
- **2026-12-19, renames in element files.** In one file per element, git's own rename detection had merged C2 (a renamed node edited on the other branch) without any driver; SPIKE-012 recorded this. With the driver and no rename detection, C2 conflicts. git pairs the renamed files and hands them to the driver, which sees `ada` deleted and `lovelace` added. A driver must detect renames at least as well as git does, or it loses a case git handled.
- **2026-12-19, R1 at first missed its target.** The first R1 replaced Bob with Rob, who share only a third of their content, below the `similar` threshold. It was redefined (Ada replaced by Eda, another engineer) so that the replacement shares exactly half.
- **2026-12-19, fallback.** With one side made unreadable by hand (`(bob:Person {id: bob, name: Bob, oops`), the driver reported it and handed the file to `git merge-file`. The result was git's usual conflict markers.

## 5. Findings

### 5.1 Series A to C, and R1

Out of 16 scenarios that expect a clean merge, and 8 real conflicts (B1–B6, C5, R1):

| Configuration | Clean and correct | Real conflicts caught | Silent damage | Conflict lines in B1–B6 and C5 |
| --- | --- | --- | --- | --- |
| line | 5 | 8 | – | 10 |
| line + driver | 15 | 7 | B5 | 12 |
| line + driver, exact renames | **16** | 7 | B5 | 12 |
| line + driver, similar renames | 16 | 6 | B5, **R1** | 12 |
| props-lead-sorted | 10 | 7 | B5 | 18 |
| props-lead-sorted + driver | 15 | 7 | B5 | 40 |
| props-lead-sorted + driver, exact renames | 16 | 7 | B5 | 40 |
| file-per-element-props | 15 | 7 | B5 | 6 |
| file-per-element-props + driver, exact renames | 16 | 7 | B5 | 30 |

`results/report.md` has every configuration and scenario.

- **Every independent edit merges, in every layout.** With the driver, A1 to A12 were all clean and correct in all three layouts. That covers insertions at one point, edits to neighbours, and two edits to one element. One file with one element per line goes from 5 to 15, and to 16 with exact rename detection.
- **The driver catches what plain git let through in one file.** B3 (a deleted node gets a new relationship) and C3 (a relationship to a renamed node's old name) are conflicts inside the driver. Before, only the strict check after the merge caught them. With exact renames, C3 is merged correctly: the new relationship follows the rename.
- **B5 merges, as in every property layout.** A changed type and a new property are different fields. Whether that is a conflict is a question for the scenario (SPIKE-011, SPIKE-012).
- **Similar renames cause silent damage (R1).** The driver took Eda for a renamed Ada and moved b's edit onto her. Exact renames left R1 a conflict. Only exact detection is safe without a person to confirm.
- **In element files, the driver adds little and cannot see across files.** Each file holds one element, so only two edits to one element (A11) reach the driver, and it merges them. B3 and C3 span files (the relationship in one, the node in another), so the driver never sees them, and they stay with the strict check.
- **Conflicts are clearer and larger.** Each conflict names the element, the field, and the three values. But the driver shows whole elements on both sides, where git shows only the changed lines: 40 lines against 18 for the property layout. And it writes them after the merged elements, not where the element stood. Showing only the conflicting fields would make them shorter.

### 5.2 Series I: identity on one file

Out of 9:

| Scheme | No driver | Driver | Driver, exact renames | Driver, similar renames |
| --- | --- | --- | --- | --- |
| sequential | 3 | 4 | 4 | 4 |
| written | 3 | 8 | 8 | 8 |
| key-name | 3 | 5 | 5 | 7 |
| random | 2 | **9** | 9 | 9 |
| hier-prefix | 1 | **9** | 9 | 9 |

- **With the driver, one file merges like one file per element.**
  - Random and hierarchical identifiers merged all nine scenarios in a single file, including the nested split.
  - Under plain git they managed 2 and 1, and SPIKE-013 found no scheme that made one file safe.
  - Insertions no longer compete for a place, because the driver merges by identifier and then sorts.
- **The identity findings of SPIKE-013 stand.**
  - Sequential identifiers still collide on concurrent creation.
  - Written identifiers still collide on homonyms (I3), loudly.
  - Name-derived keys still lose I7 and I8, unless renames are detected by similarity. That is the mode R1 shows to be unsafe.

### 5.3 Costs and limits

- **Not every merge runs it.** The driver runs only where a clone has it configured. Hosted pull-request merges and jj do not run custom drivers (the note's survey), and get plain git's result. So everything the driver catches must also be caught by the strict check, which runs anywhere.
- **It sees one file at a time.** Anything that spans files (references between element files, bridges between graphs) is outside it.
- **Tree-level conflicts never reach it.** A file deleted on one side and changed on the other, or added on both sides at one path, is settled or reported by git before any driver runs.
- **It normalizes.** The merged file is written in canonical form, so a hand-written file that was not canonical changes shape at its first merge. That is a feature where the layout is enforced, and noise where it is not.
- **Speed.** A 100,000-element file with 100 scattered edits on each side merged in 1.25 s in Python, against 0.02 s for `git merge-file`. A version in Rust inside relate-gram would be faster. Either is small beside the time a person spends on a merge, and it is paid only for files both sides changed.
- **Unreadable input falls back** to git's line merge (Notes), so a broken hand edit never blocks a merge.

## 6. Conclusion

**For RFC-009 7.6 and 7.7, and the note's tension in 3.7.** Full definitions, the one-definition rule, and a driver with the merge base are enough to merge by property. Sparse statements are not needed for merging. The base tells a real conflict from a restated old value, which union merging could not (SPIKE-012). With the driver, one element per line in one file merged every independent edit. The trade between line tools and property-level merging that SPIKE-011 found is gone wherever the driver runs, and comes back wherever it does not.

**What this means for the candidate directions.**
- **The layout should still work without the driver.** Hosted merges ignore it, so the plain-git result is the floor: one file per element merged 15 of 16 without it, one file merged 5.
- **With the driver, either layout reaches the ceiling.** A single file becomes viable, which is what line tools and agents writing in bulk prefer.
- **The strict check stays the safety net.** It runs on every merge, wherever it happens. The driver catches some of the same cases earlier, inside one file.
- **Rename detection is worth having, exact only.** Without it, the driver loses a rename that git's file rename detection merged. With similarity it causes silent damage.
- **Proposals (the note's 2.8) are the remaining case for a statement short of a definition.** That belongs to SPIKE-015.

**Requests and follow-ups this adds** (recorded in the note's section 4.10):
- relate-gram: **a merge driver command** (for example `relate-gram merge %O %A %B %P`) built on its own reader. It would merge by element and property with the base, detect exact renames, report references to deleted nodes, name the field in each conflict, and fall back to the line merge on unreadable input. It needs a way to install it into a clone's git configuration. *Measured: SPIKE-014.*
- relate-gram: **conflicts that show only the conflicting fields, where the element stood.** *Measured: SPIKE-014, conflict sizes.*
- tree-sitter-gram: **labels as a visible node** is needed only if a Mergiraf-based driver is chosen; a driver on relate-gram's reader does not need it. *Measured: SPIKE-014, Notes.*

Text for RFC-009 when it is next revised:

> Measured on 25 merge scenarios and 9 identity scenarios (SPIKE-014): a git merge driver that reads gram and merges by element and property with the merge base made every independent edit merge cleanly in every layout tested, and raised a single file with one element per line from 5 to 16 of 16, with exact rename detection. With unique identifiers, one file then merged every concurrent creation, as one file per element does without a driver. Rename detection by similarity caused silent damage and should not be used. Because hosted merges do not run drivers, the plain-git result remains the floor, and the strict check after the merge remains the safety net.

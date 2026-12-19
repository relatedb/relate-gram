---
id: SPIKE-012
title: Union Merging, a Strict Check and Tombstones
status: done
rfcs: [RFC-009]
created: 2026-12-19
---

# SPIKE-012: Union Merging, a Strict Check and Tombstones

## 1. Question

git can be told to resolve every conflict in a text file by keeping the lines of both sides: the `union` merge driver, switched on per file by a line in `.gitattributes` (`*.gram merge=union`). The merge never stops. Whatever is wrong in the result must then be found by a check run afterwards.

This spike asks whether that combination works for gram. It measures each part:
- **union merging**: does it remove false conflicts?
- **a strict check after the merge**: does it catch what union lets through, and what plain merges let through silently?
- **tombstones**, a line left in place of a deleted element: does a deleted element stop coming back?
- **combining two definitions** of one element when they don't contradict: is relaxing relate-gram's one-definition rule worth it?

It answers RFC-009 open question 7.7 (can the rule that an element is defined only once stay as it is?). It adds rows to the rubric for false conflicts, silent damage and conflict legibility (R1, R2, R3).

## 2. Method

The harness (`harness/run12.py`) reuses SPIKE-011's layout writer and SPIKE-010's 24 scenarios and model. It runs a matrix of three choices.

**Layouts.** Four from SPIKE-011:

| Layout | Shape |
| --- | --- |
| `line` | one file, one element per line, by identifier (close to today's export) |
| `props-lead-sorted` | one file, one property per line, sorted keys, leading commas |
| `file-per-element` | one file per element, one line in each |
| `file-per-element-props` | one file per element, one property per line, sorted keys |

**Merge.** git's default, or `*.gram merge=union` in a committed `.gitattributes`.

**Tombstones.** None; for every element that disappears (deleted or renamed away); or for deletions only. A tombstone is the element's identifier with a reserved label or type and nothing else:

```
(gram:Tombstone)
(ada)-[w1:Tombstone]->(relate)
```

It replaces the element's block where the block stood, or the contents of its file. gram has no notation for a deletion, so the reserved names are a convention of this spike.

**Reads.** Every merged repository is read three ways. The files are joined as `cat` would join them, checked with `relate-gram check`, and loaded.

| Read | What fails |
| --- | --- |
| lenient | today's loader: any error. Warnings pass; tombstones are dropped after loading, and a relationship to one keeps an empty node |
| strict | also a node that is referenced but never defined (`id.reference-only`, today a warning), and any relationship to a tombstone |
| combine | as strict, but when the only errors are second definitions (`id.duplicate-definition`), the definitions of each element are combined first. Labels are joined and properties are joined; one key with two values, or a tombstone beside a definition, is an error |

**Classification.** A merge either stops with a git conflict, or completes, and then the read either fails ("check fails") or gives a graph, which is right or wrong. For the 16 scenarios that expect a clean merge, only a right graph counts. For the 7 real conflicts (B1–B6, C5), a git conflict or a failed check counts as caught. Any wrong graph that loads is *silent damage*. C3 (a relationship added to a node's old name after a rename) accepts a conflict or the relationship on the new name.

Twenty configurations × 24 scenarios × 3 reads. To reproduce, from `harness/`:

```
python3 run12.py ../../../../target/release/gramtool ../../../../target/release/relate-gram WORKDIR [CONFIG,...] [SCENARIO,...]
python3 report12.py WORKDIR > ../results/report.md
```

`results/results.json` holds every outcome with its detail; `results/report.md` has all sixty rows.

## 3. Time-box

One working session: hand checks, the harness, two rounds of runs, and this write-up.

## 4. Notes

- **2026-12-19, hand checks.** `relate-gram check` already reports the cases union produces:
  - a key repeated in one record (`key.duplicate`) and a second definition (`id.duplicate-definition`) are errors, each pointing at both places;
  - a node referenced but never defined is only a warning (`id.reference-only`), and the file loads with an empty node.

  So the strict read is today's check with that one warning raised to an error.
- **2026-12-19, combining needs a parser.** `gram-frame table` drops the second definition of an element, after reporting it, so the combine read cannot use it. It parses the merged text itself: it joins each block into one line and reads it with SPIKE-010's line parser.
- **2026-12-19, union splices multi-line blocks.** In `props-lead-sorted`, two branches each added a node at the same place (A4). Their blocks share identical lines (`})` and a blank line), and union kept one copy of them, so the first node lost its closing line:

  ```
  (dee:Person {
    id: dee
    , name: Dee
  (eve:Person {
  ```

  That is a syntax error, so the check caught it. Nothing guarantees the spliced text is always invalid.
- **2026-12-19, git follows renames.** In `file-per-element-props` without tombstones, one branch renamed `ada` to `lovelace` (moving `nodes/ada.gram` to `nodes/lovelace.gram`) while the other edited `ada`. git's rename detection matched the two files and applied the edit to `lovelace.gram`, so C2 merged clean and correct. Tombstones for renames leave a modified `ada.gram` behind, so git sees no rename and C2 conflicts. That is why the deletions-only variant was added. With one line per file, the renamed file shares too little with the old one to be detected.

## 5. Findings

### 5.1 The main rows

With the strict read (the full table, with lenient and combine reads, is in `results/report.md`):

| Configuration | Clean and correct (of 16) | git conflict | Check fails | Real conflicts caught (of 7) | Silent damage |
| --- | --- | --- | --- | --- | --- |
| line, lenient read (today) | 5 | 11 | 0 | 6 | B3, C3 |
| line | 5 | 11 | 0 | 7 | – |
| line + union | 9 | 0 | 6 | 5 | B2, C2, C5 |
| line + union + tombstones | 9 | 0 | 7 | 7 | – |
| props-lead-sorted | 10 | 6 | 0 | 6 | B5 |
| props-lead-sorted + union + tombstones | 12 | 0 | 4 | 6 | B5 |
| file-per-element | 11 | 5 | 0 | 7 | – |
| file-per-element + union + tombstones | 11 | 0 | 5 | 7 | – |
| file-per-element-props | 15 | 1 | 0 | 6 | B5 |
| file-per-element-props + tombstones | 14 | 2 | 0 | 6 | B5 |
| file-per-element-props + tombstones for deletions | 15 | 1 | 0 | 6 | B5 |
| file-per-element-props + union + tombstones for deletions | 15 | 0 | 1 | 6 | B5 |

B5 (one branch changes a relationship's type, the other sets a property on it) merges in every property layout, as in SPIKE-011. Whether it is a conflict at all is a question for the scenario, not the layout.

### 5.2 What each part does

**The strict check removes all silent damage in every layout without union**, except B5. B3 (a deleted node gets a new relationship) and C3 (a relationship to a renamed node's old name) both leave a node that is referenced but never defined. Today that is a warning, and the merge loads a placeholder. As an error it catches both. This is the cheapest result of the spike: no change to git, the files or the layout.

**Union removes every git conflict, and turns each into either a clean merge or a failed check.**
- **In a single file with one element per line it is the largest gain:** 5 → 9 clean. Two insertions at the same point (A4, A5, A6, C1) are now kept side by side.
- **Two edits to one element become two definitions**, which the one-definition rule reports with both locations (A2, A3, A11, C6).
- **In multi-line layouts union can splice blocks** (Notes). It produced syntax errors here; it could produce valid text that is wrong.
- **In file-per-element layouts it changes little.** Each file holds one element, so union only turns same-element git conflicts into failed checks.

**Without tombstones, union brings deleted elements back silently.** A deleted element that the other branch edited comes back as the edited copy (B2, C5). A renamed node comes back beside its new name (C2). A plain merge conflicts in these cases. Union keeps the edited lines and nothing remains to say the element was deleted.

**Tombstones close that, and only that.** With union, a tombstone next to the edited copy is a second definition, so the check fails (B2, C5, C2). Without union, tombstones change nothing in a single file. A delete against an edit already conflicts in git, as a modify/delete conflict when the element has its own file. Tombstones for renames cost the element files git's rename detection (C2: clean → conflict). Tombstones for deletions only keep it.

**Combining definitions is not worth it.** Across all configurations the combine read gained one scenario: A8 in `line + union`. Two neighbouring nodes each gained a property neither had before, so the two copies did not disagree. Without tombstones it also caused silent damage. In A10, union kept a deleted node beside its neighbour's edit; the strict read rejected the second definition of the neighbour, but the combine read accepted it and brought the deleted node back. Two full definitions disagree on every value either side changed, because the other side restates the old value. Only the merge base can tell them apart.

### 5.3 Costs and limits

- **The merge commits before anything is checked.** Under union, `git merge` always succeeds. The check must run as a gate: a hook, a CI job, or the tool that made the merge. A failed check after a merge is fixed by editing the merged files. relate-gram's errors point at both definitions, which locates the problem as well as conflict markers do, but the broken state is already a commit.
- **Union is a local setting.** `.gitattributes` names a merge driver, and each tool decides whether to honour it. The design note's survey assumed hosted pull-request merges and jj ignore it; this spike ran only command-line git. Anyone merging elsewhere gets plain merges, so the strict check is the part that must hold everywhere.
- **Tombstones accumulate.** Nothing in git says when every branch that might still edit an element has merged, so a tombstone can never be safely dropped by rule. It can be dropped by policy (an age, a release). That is not measured here.
- **git's rename detection is a heuristic.** It needs the old and new files to be similar (by default at least half the same). It is limited in large changes (`merge.renameLimit`), so a rename that git does not detect becomes a modify/delete conflict, never silent damage.

## 6. Conclusion

**Answer to RFC-009 7.7.** The rule can stay as it is, and it should. It is what makes union merging safe: union turns two edits of one element into two definitions, and the rule reports them with both locations. Relaxing it to combine agreeing definitions gained one scenario in this suite and, without tombstones, brought back a deleted node silently. Merging by property needs the merge base, which only a merge driver has (SPIKE-014). The design note's tension between the rule and union merging (its section 3.7) is better described as a division of labour: union never stops, and the rule decides what is wrong.

**What this means for the candidate directions.**
- **A strict check after every merge is the one thing every direction needs.** It costs nothing in the files, catches what plain git lets through (B3, C3), and catches what union lets through when tombstones are present. Today it needs one warning raised to an error.
- **Union plus tombstones plus the strict check is a coherent single-file option.** With one element per line it merged 9 of 16 cleanly, up from 5, with no silent damage. Every other case failed a located check instead of stopping the merge. It depends on a local git setting and on a gate after the merge.
- **The element-file layout gains almost nothing from union.** Its best configuration is plain git, the strict check, and tombstones for deletions only: 15 of 16 clean, one git conflict (A11), and silent damage only on the debatable B5.
- **Tombstones are needed only where union is used.** Their notation, and when they may be dropped, become questions only if union is chosen.

**Requests and follow-ups this adds** (recorded in the note's section 4.11):
- relate-gram: **a strict mode for `check`** in which `id.reference-only` is an error. The design note already listed it after SPIKE-010; this spike measured it on every layout. *Measured: SPIKE-012.*
- relate-gram: **keep the one-definition rule** (ADR-001, ADR-004). Its amendment is no longer pending on union merging, only on SPIKE-014's sparse statements. *Measured: SPIKE-012.*
- gram notation: **a tombstone**, if union is chosen. The spike used a reserved label and type; a notation would keep them out of user vocabulary. *Measured as a convention; a request only if union is chosen.*

Text for RFC-009 when it is next revised:

> Measured on 24 merge scenarios (SPIKE-012): raising relate-gram's warning for a referenced but undefined node to an error removes all silent damage that plain git merges leave in gram, in every layout tested, apart from one scenario whose expected outcome is debatable. `merge=union` raises one-element-per-line files from 5 to 9 clean merges out of 16, but only with tombstones for deletions; without them, union brings deleted elements back silently. Combining two definitions of one element without the merge base gained one scenario and lost another to silent damage, so the one-definition rule stays.

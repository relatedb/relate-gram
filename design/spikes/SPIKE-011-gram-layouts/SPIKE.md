---
id: SPIKE-011
title: gram Layouts under Plain git
status: done
rfcs: [RFC-009]
created: 2026-12-19
---

# SPIKE-011: gram Layouts under Plain git

## 1. Question

gram does not fix how a file is laid out. An element can be one line or span several. Elements can be in any order, in one file or many. Which layout merges best under plain `git merge`, and what does each layout cost the line tools (grep, head, split, cat) that make hand editing work?

This answers RFC-009 open question 7.6 (can one element per line coexist with merging by property?). It gives the layout rows of the rubric for false conflicts, silent damage, line tools and diff locality (R1, R2, R5, R8).

## 2. Method

The spike reuses SPIKE-010's harness: the same model, the same 24 scenarios (series A, B and C of the design note's scenario suite), the same run and the same classification. Only the writer changes. `harness/layouts.py` defines a layout by four choices:

| Choice | Values |
| --- | --- |
| lines | `line`: one element per line. `props`: one property per line, with a comma after each property but the last (gram has no trailing comma). `props-lead`: one property per line with a leading comma (`  , name: Ada`), so the first lines never change when a property is added |
| separation | none, or a blank line between elements; optionally a blank line between properties (`spaced`) |
| order | `id`: by identifier, nodes before relationships. `hash`: by a hash of the identifier. `grouped`: each node followed by its outgoing relationships |
| files | one file; one file per element (`nodes/ada.gram`, `rels/w1.gram`); one file per node holding its outgoing relationships |

Property order is either the order the properties were set (as relate-gram's export writes them) or sorted by key, with `id` always first.

**Edits are minimal.** A branch's change rewrites only the blocks of the elements it touches, inserts a new element at its place in the order, removes a deleted one, and leaves a renamed node where it stood. This is how a careful person or a formatting tool edits; any other byte change would only add conflicts.

**Reading back.** All `.gram` files of the repository are joined as `cat` would join them and loaded through relate-gram. So every layout is also a test that its pieces compose by concatenation.

**Line tools.** `run11.py` writes a graph of 40 nodes and 40 relationships in each layout, then checks:
- `grep` for a node's identifier returns its whole element (10 nodes);
- `head -n K` parses for K = 1 to 30;
- the pieces of `split -l 5` each parse;
- two halves written separately and joined with `cat` give the whole graph.

"Parses" means `relate-gram check` accepts the piece.

Fourteen layouts were run. To reproduce, from `harness/`:

```
python3 run11.py ../../../../target/release/gramtool ../../../../target/release/relate-gram WORKDIR [LAYOUT,...]
python3 report11.py WORKDIR > ../results/report.md
```

`gramtool` is SPIKE-010's tool (`SPIKE-010-merge-baseline/tool/`). `results/` holds the raw `results.json`, `edits.json` and `tools.json`.

## 3. Time-box

One working session. It was spent as planned: a gram syntax check, the layout writer, three rounds of runs, and this write-up.

## 4. Notes

- **2026-12-19, syntax.** Before writing any layout, multi-line forms were checked against `relate-gram check`:
  - elements spanning several lines parse;
  - labels on a continuation line parse;
  - nodes and relationships interleaved parse;
  - leading commas parse;
  - a trailing comma in a record is a syntax error;
  - a record with newlines but no commas is a syntax error.

  The missing trailing comma is why the `props-lead` style exists.
- **2026-12-19, file names.** The first run failed to load anything: the joined file was named `…joined.gram`, and relate-gram read `joined` as the gram kind (from the `name.kind.gram` convention). It was renamed. The same convention will matter for any layout that names files after elements: `w1.gram` is fine, `w1.rel.gram` is not.
- **2026-12-19, added variants.** The first round showed that most property-per-line losses came from two edits landing on neighbouring lines. Three variants were added to measure that: sorted keys, sorted keys with conventional commas (to isolate the comma), and a blank line between properties. The best single-file result still conflicted on every concurrent insertion. One file per element with property lines inside was added last, because it is the vault's shape written in gram.
- **2026-12-19, correction to SPIKE-010.** The report here counts expected-clean scenarios from the scenario definitions. That count is 16 (A1–A12, C1, C2, C4, C6), not the 13 SPIKE-010 stated, although SPIKE-010's own rows add up to 16. SPIKE-010's SPIKE.md and the design note were corrected; the measured counts did not change.

## 5. Findings

### 5.1 Merges

Out of 16 scenarios that expect a clean merge (FC marks a false conflict; B is the six real-conflict scenarios):

| Layout | Clean | False conflicts | B caught | B missed | C3 (add to old name) |
| --- | --- | --- | --- | --- | --- |
| line | 5 | A2, A3, A4, A5, A6, A8, A10, A11, C1, C2, C6 | 5 | B3 | wrong |
| line-hash | 4 | A1, A2, A3, A5, A6, A8, A9, A10, A11, C1, C2, C6 | 5 | B3 | wrong |
| line-spaced | 6 | A2, A3, A4, A5, A6, A10, A11, C1, C2, C6 | 5 | B3 | wrong |
| line-spaced-hash | 7 | A2, A3, A5, A6, A9, A11, C1, C2, C6 | 5 | B3 | wrong |
| line-grouped-spaced | 6 | A2, A3, A4, A5, A6, A7, A10, A11, C2, C6 | 6 | – | conflict |
| props | 9 | A2, A4, A5, A6, A11, C1, C6 | 4 | B3, B5 | wrong |
| props-lead | 9 | A2, A4, A5, A6, A11, C1, C6 | 4 | B3, B5 | wrong |
| props-lead-hash | 9 | A2, A5, A6, A9, A11, C1, C6 | 4 | B3, B5 | wrong |
| props-sorted | 10 | A4, A5, A6, A11, C1, C6 | 4 | B3, B5 | wrong |
| props-lead-sorted | 10 | A4, A5, A6, A11, C1, C6 | 4 | B3, B5 | wrong |
| props-lead-sorted-spaced | 11 | A4, A5, A6, A11, C1 | 4 | B3, B5 | wrong |
| file-per-element | 11 | A2, A3, A11, C2, C6 | 5 | B3 | wrong |
| file-per-node | 9 | A2, A3, A5, A6, A11, C2, C6 | 5 | B3 | wrong |
| **file-per-element-props** | **15** | A11 | 4 | B3, B5 | wrong |

For comparison, SPIKE-010: gram as exported 3, the markdown vault without its sidecar and views 12.

The false conflicts fall into three groups. Each layout choice removes one group and none removes all three.

1. **Two edits to one element** (A2, A3, A11, C2, C6). With one element per line these always conflict, whatever the order or the files. Putting properties on their own lines removes A3 and C2. Sorted keys remove A2: a new key no longer lands right after the edited one. A blank line between properties removes C6. A11 (remove one property, change the one above it) stays in every layout: the removal starts on the line right after the edit.
2. **Edits to neighbouring elements** (A8, A10, and A1 or A9 under hash order). A blank line between elements removes some. It does not remove A10, because git's diff can slide a deleted block across identical blank lines until it touches the neighbour. Property lines remove them, because an element's first and last lines rarely change. Separate files remove them all.
3. **Two insertions at one point** (A4, A5, A6, C1). Both branches add an element that sorts into the same gap, and git cannot order two insertions at one place. Hash order moves the gap at random: it fixed A4 and broke A1 and A9. No single-file layout fixes this group. One file per element does, because each new element is a new file; one file per node fixes A4 but not A5 or A6 (two relationships from one node).

**Hash order gains nothing.** It traded one false conflict for another in every pairing, and it gives up a readable order.

**Grouping relationships with their source caught B3 and C3, by accident.** In this base graph the deleted or renamed node `gram` happens to sort right after `cy`, the source of the new relationship, so the insertion touches the deletion. With other identifiers the same scenarios merge silently. It also cost A7.

**The comma style made no difference in this suite.** `props-sorted` and `props-lead-sorted` have the same results. By inspection, they differ in one case the suite does not hold: one branch appends a key that sorts last, and the other edits the key before the current last one. With conventional commas the append also rewrites the last line, which then touches the other edit. Appending also costs one more changed line in every diff. A trailing comma in gram would make the leading-comma style unnecessary.

**Property layouts miss B5.** One branch changes a relationship's type and the other sets a property on it. With properties on their own lines these are different lines, so the merge is clean, and the result has the new type with the new property. Whether that is a conflict is a question for the scenario: a Cypher relationship's type cannot change (a retype is a delete and a create), but a gram line can. It is counted as missed here, as in SPIKE-010.

**No layout catches B3 or fixes C3 reliably.** A branch that deletes a node and a branch that adds a relationship to it (B3), or to its old name (C3), change different places in every layout. Detection must be semantic: SPIKE-012's strict check.

### 5.2 Line tools and diff size

On the 80-element graph:

| Layout | Lines | grep finds whole element (of 10) | head -n K parses (of 30) | split -l 5 pieces parse | cat of two halves loads | Lines added for a node / relationship |
| --- | --- | --- | --- | --- | --- | --- |
| line, line-hash | 80 | 10 | 30 | 16 of 16 | yes | 1 / 1 |
| line-spaced, -hash, -grouped | 159 | 10 | 30 | 32 of 32 | yes | 2 / 2 |
| props, props-lead, -sorted, -hash | 439 | 0 | 10 | 48 of 88 | yes | 5 / 4 |
| props-lead-sorted-spaced | 638 | 0 | 9 | 8 of 128 | yes | 7 / 5 |
| file-per-element, file-per-node | 80 in 80 or 40 files | 10 | 30 | 16 of 16 | yes | 1 / 1 |
| file-per-element-props | 480 in 80 files | 0 | 4 | 40 of 96 | yes | 5 / 3 |

- **One element per line is the only layout where line tools see elements.** As soon as an element spans lines, `grep` returns a fragment, and `head` and `split` cut elements in half.
- **With a file per element, the file becomes the unit.** `ls`, `cat`, `find`, `rm`, `mv` and `grep -l` work on whole elements, and the lines inside a file can be laid out for merging. `split -l` stops being the way to divide a graph; moving files is. Every layout composes by `cat`.
- **Changing one property is one changed line in every layout.** Adding an element costs one line per property in the property layouts.

### 5.3 Costs not measured here

- **File count.** At the target of 100k elements, one file per element is 100k files. git copes with that, but status, checkout and clone times need measuring (SPIKE-018).
- **File names.** A file named after an element needs a rule for identifiers that are not safe file names. It also needs one for case: on macOS and Windows file systems, `Ada.gram` and `ada.gram` are the same file, while `Ada` and `ada` are different gram identifiers.
- **Anonymous relationships.** A file per relationship needs a name. The harness used a hash of source, type and target, which collides for parallel relationships. Identity is SPIKE-013's question.
- **Labels.** In every layout here, labels stay on the element's first line, so two branches adding different labels to one node still conflict (not in the suite; A3 adds a label on one branch only).

## 6. Conclusion

**Answer to RFC-009 7.6.** In one file, no: either an element is one line and every second edit to it conflicts, or it spans lines and line tools stop seeing whole elements. With one file per element, yes, in the sense that matters. The file becomes the element, and the lines inside it are free to be one per property. That layout merged 15 of 16 independent-edit scenarios cleanly under plain git, better than the markdown vault without its generated files (12). It loads by plain `cat` of the folder.

**What this means for the candidate directions.**
- One form cannot serve every purpose, but one notation can. A folder of element files (one property per line, sorted keys, leading commas) is a candidate *merge form*. A single file with one element per line is the *stream form*, for grep, head, split, pipes and agents writing in bulk. `cat` of the folder is already a valid gram file; a formatter turns it into the stream form, and a splitter turns the stream form back into a folder.
- Within one file, the best layout found is one property per line with sorted keys and a blank line between properties (11 of 16). It still conflicts on every concurrent insertion at one point. A gram-aware merge driver (SPIKE-014) or union merging (SPIKE-012) is the only way to remove those in a single file.
- No layout handles deletion against a new reference (B3) or a rename against the old name (C3). Both need a semantic check after the merge.
- Hash order and grouping relationships with their source are not worth their cost.

**Requests and follow-ups this adds** (recorded in the note's section 4.12):
- gram notation: **allow a trailing comma in a record**, so property-per-line files need no leading-comma style and appending a property changes one line. *Measured: syntax check; difference by inspection.*
- relate-gram: **a canonical layout to write and check** (`export` and `normalize` with a layout option, `check` reporting layout drift), and **a splitter and joiner** between the folder and stream forms. *Pending SPIKE-012 to SPIKE-014.*
- relate-gram: **a file-naming rule** for element files that handles unsafe characters, case-insensitive file systems and the `name.kind.gram` convention. *Measured for the kind convention (Notes); the rest by inspection.*

Text for RFC-009 when it is next revised:

> Measured on 24 merge scenarios with plain git (SPIKE-011): fourteen gram layouts merged between 4 and 15 of 16 independent-edit scenarios cleanly. One element per line in one file merged 5. One file per element, with one property per line and sorted keys inside, merged 15, against 12 for the markdown vault without its generated files. In a single file, no layout avoids conflicts when two branches insert at the same point, and no layout detects a deletion against a new reference.

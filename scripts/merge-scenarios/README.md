# Merge scenarios

What happens when two branches change one graph and git merges them. The scenarios are the series A, B and C of
SPIKE-010 (`design/spikes/SPIKE-010-merge-baseline`): a base graph and a change on each of two branches, such as
"set a property on two distant nodes" or "delete a node; add a relationship to it". `run.sh` applies each to a
scratch git repository with real `git merge`, runs `relate-gram check --strict` on every merge that git accepted,
and prints one result per scenario.

```bash
cargo build --release
scripts/merge-scenarios/run.sh            # the table for today's export; compare with expected.txt
```

`cargo test --test merge_scenarios` runs it and compares the table with `expected.txt`.

## Reading the table

| Result | Meaning |
|---|---|
| `ok` | merged without a conflict, passed the check, and is the graph a correct merge gives |
| `FC` | a false conflict: the edits are independent and git stopped anyway |
| `c` | a conflict where one is right |
| `caught` | merged without a conflict into a graph the check rejects |
| `WRONG` | merged without a conflict, passed the check, and is not the right graph |
| `MISS` | a conflict was expected; merged cleanly and passed the check |
| `miss*` | as `MISS`, the accepted miss of ADR-020 section 2.4 (a relationship's type changed on one branch, a property set on it on the other: scenario B5) |

The first summary line counts the 16 independent edit pairs of RFC-009 section 2 (series A, and C1, C2, C4, C6)
that merged without a conflict. On today's export it is 3 of 16 (A1, A7, A12), the figure in the RFC.
`WRONG` and `MISS` are silent damage; `caught` is damage the strict check stops. On a layout where B5 merges
cleanly (one property per line), it shows as `miss*`.

## Forms

A form says how a graph is written into the repository. `export` writes one file as `relate-gram normalize`
does, which is today's export. A later layout adds a form to `run.sh` (`form_write`, `form_join`) and is measured on
the same scenarios: `run.sh export NEWFORM` prints a section for each.

## The scenario files

`scenarios/<id>/` holds `base.gram`, `ours.gram` and `theirs.gram` (the graph before and after each branch's
change), `expected.gram` (what a correct merge gives, absent when a conflict is expected) and `scenario.txt`.
They were rendered from SPIKE-010's `scenarios.py` by `port-from-spike.py`, which is kept for provenance; the
script needs only the committed files.

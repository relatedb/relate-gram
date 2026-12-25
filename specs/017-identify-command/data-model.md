# Data model: `identify`

Types are internal unless marked; names are indicative.

## Writer (src/writer.rs)

| Name | Holds | Rule |
|---|---|---|
| `Prefix` | a root prefix `w` + 10 characters of `a-z2-7`, or a delegated prefix `<root>_N` (`_N` repeated) | ADR-023 2.3; a prefix given by `--prefix` must parse as one |
| `WriterState` | optionally the prefix and the next counter, and a map prefix to next delegation number | read from the state file; absent is "none"; a file holding only delegations (written by `--prefix X --delegate`) has no prefix of its own |
| `Source` | where the state came from: flag, environment, file, or drawn | decides whether the file is updated (a flag or environment prefix does not touch the file; a delegation is still recorded) |
| `Counter` | the next decimal number of a prefix | grows by one per identifier written |

State transitions: none → drawn (file created); file → file with the counter advanced by the number of identifiers this run takes (before the graph is written); file + `--delegate` → file with the delegation number advanced.

## Selection and generator (src/identify.rs)

| Name | Holds | Rule |
|---|---|---|
| `Selection` | `Anonymous` (default) or `All` | `All` selects elements that have an identifier too |
| `Generator` | `PrefixCounter` or `Property(name)` | `Property` applies to nodes; relationships take a `PrefixCounter` suffix |
| `Plan` | for each selected element: old identifier (if any), new identifier | built before anything is written; carries the refusals |
| `Mapping` | the pairs old to new of selected elements that had an identifier, in the canonical order of the old identifiers | written only with `--mapping FILE` |
| `Report` | elements read, kept and named; generator; prefix and counter range; files changed | to standard error, or as JSON (contracts/cli.md) |

Invariants after a run: every element has an identifier; every identifier that was in the input and not selected is unchanged; every reference to a renamed identifier is rewritten; a relationship identifier written by the run is `<source>~<suffix>` with the source equal to the identifier of its start node; no identifier is defined twice.

## Refusals (all exit status 2, nothing written)

| Cause | Named in the message |
|---|---|
| input rejected by the join check | the diagnostics of the check |
| a construct the canonical form does not cover | the reason, as `normalize` gives it |
| `property:NAME`: missing property, unusable value, value used twice or equal to another node's identifier | the nodes, by position |
| prefix and counter would reissue an identifier of the input | the first such identifier |
| state file unreadable or malformed; lock held | the file |
| `--prefix` that is not a root or delegated prefix; `--start` without `--prefix` | the rule |
| a directory with files and no layout root | the directory |

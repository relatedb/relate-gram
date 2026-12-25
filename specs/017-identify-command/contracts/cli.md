# Command contract: `identify`

```
relate-gram identify INPUT [-o FILE] [--all] [--generate prefix-counter|property:NAME]
                           [--prefix PREFIX] [--start N] [--mapping FILE|-] [--json] [-q]
relate-gram identify --delegate [--prefix PREFIX]
```

`INPUT` is a gram file, `-` (standard input), or a layout directory (a directory that holds files and no layout root is refused).

## Behavior

- Default: names the elements that have no identifier; every other identifier is kept as written. `--all` names every element and rewrites references.
- A file is rewritten in place; `-o FILE` writes there instead; `-` writes to standard output unless `-o`. A directory is rewritten in place; the files it changes are listed in the report.
- `--generate` default `prefix-counter`. `--prefix` and `--start` give the writer's prefix and counter and make the command ignore the environment and the state file for those values.
- `--delegate` prints the next sub-prefix on standard output, records it, and reads no graph.
- `--mapping FILE`: lines `old<TAB>new` for each renamed element that had an identifier; `-` is standard output and is refused when the graph also goes there. Without it, `--all` says on standard error that the old identifiers are not recorded.

## Report (standard error)

```
identify: 1,204 elements read, 1,167 kept, 37 named
generator: prefix-counter, prefix w4k2m7qxa3c, counter 41..77
changed: people.gram
```

`--json` prints one object with the same facts on standard output when no graph is written there: `read`, `kept`, `named`, `generator`, `prefix`, `from`, `to`, `files` (names). With `--all` and no `--mapping` a line says the old identifiers are not recorded.

## Exit status

| Status | Meaning |
|---|---|
| 0 | success, including nothing to do |
| 2 | usage error, or an input error: parse error, join-check error, refused prefix, generator refusal, unreadable state |

Usage errors: `--start` without `--prefix`; an option the command does not have (`--some` among them); `--all` with `--delegate`; `--delegate` with an input; `-o` with a directory; `--prefix` that is not a prefix of ADR-023 2.3; `--mapping -` together with a graph on standard output; an unknown generator.

## Environment

`RELATE_GRAM_WRITER` (a prefix) and `RELATE_GRAM_COUNTER` (its next counter, default 1); used when `--prefix` is absent and before the state file.

## Library (public)

`relate_gram::identify::{identify, IdentifyOptions, Selection, Generator, Identified}` take the texts of the input files (and, for a directory, the file count of its root) and return the new texts by name, the report and the mapping. They read no files and no state; the writer's prefix and counter are arguments.

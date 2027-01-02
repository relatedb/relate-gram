# Implementation Plan: The match command

**Branch**: `claude/sharp-goldberg-njo0ja` (spec directory `021-match-command`) | **Date**: 2027-01-01 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/021-match-command/spec.md`; ADR-026.

## Summary

Add `relate-gram match`: patterns written as gram, matched over text inputs, answered in gram. It reuses the strict
check to read the inputs, the Relate profile for typed values, and the canonical writer for output. No database.

## Technical Context

**Language/Version**: Rust 1.99 (pinned) | **Dependencies**: `gram-frame` =0.1.11, `gram-value`; none added
**Storage**: N/A | **Testing**: `cargo test` (`tests/matching.rs`); `relate` only in the comparison test and as today
**Project Type**: library and CLI | **Performance**: at most twice `check --join` on the same input (SC-006)
**Constraints**: public Relate API only; no `unsafe` | **Scale**: up to 1,000 patterns, 64 KiB of pattern text

## Constitution Check

| Principle | Check |
|---|---|
| I Design before code | ADR-026 accepted; its 2.6 amended from a probe (research R1). Pass |
| II Strict subset, loud failures | Patterns and data keep the data profile; unsearched files are reported. Pass |
| III Identity | Identifiers are read and written as they are; none generated. Pass |
| IV Round trip | Output is written by the canonical writer. Pass |
| V Public interfaces only | No new use of Relate. Pass |
| VI Test first | Each story's tests are written and seen to fail before its code. Pass |

Re-checked after design: unchanged.

## Project Structure

```text
src/matching/mod.rs       # Pattern, Graph, matching, result document; public: parse_patterns, search
src/matching/pattern.rs   # splitting and reading pattern text
src/matching/graph.rs     # one input to definitions, including dropped ones
src/profile.rs            # a pattern mode
src/canonical.rs          # visibility only, if needed
src/lib.rs, src/main.rs, src/help.rs
tests/matching.rs         # CLI behaviour and the comparison with Relate
demos/16-match-without-tools/  # the match half
docs/quickstart.md, docs/supported-gram.md, README.md, CHANGELOG.md, CLAUDE.md
```

**Structure Decision**: a module directory beside the other commands' modules; tests through the built command, as
`tests/exit_status.rs` does.

## Complexity Tracking

None.

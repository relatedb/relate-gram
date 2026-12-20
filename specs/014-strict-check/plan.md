# Implementation Plan: The Strict Check and the Merge-Scenario Harness

**Branch**: `claude/rfc-009-implementation-plan-6bc012` | **Date**: 2026-12-20 | **Spec**: [spec.md](spec.md)

Implements ADR-020 (accepted; parent RFC-009). It names ADR-020's sections and does not restate them.

## Summary

`relate-gram check --strict INPUT...` reads each input with the existing per-file read-and-plan step, then joins the plans by identifier and reports the cross-file findings of ADR-020 sections 2.2 and 2.3. A library function does the joining so the command stays a thin shell around it. A shell harness in `scripts/` applies the SPIKE-010 scenarios to real `git merge` and runs the check on each result; one demo in `demos/` shows a clean merge the check rejects.

## Technical Context

**Language/Version**: Rust (the pinned toolchain); POSIX shell for the harness and demo; no new dependencies.
**Primary Dependencies**: `relate` (not used by this feature), `gram-frame` through the existing `read`/`profile` modules.
**Storage**: none. `check --strict` reads text only (FR-011).
**Testing**: `cargo test` (new `tests/strict.rs` over fixture directories; `tests/cli.rs` additions); `demos/run.sh`; harness self-check.
**Target Platform**: macOS and Linux, where `git` 2.24 or later is installed.
**Performance Goals**: 100,000 elements checked in 5 seconds in release mode (provisional, SC-004), measured by an ignored test in `tests/perf.rs`.
**Constraints**: public Relate items only (constitution V); single-file `check` unchanged (FR-002).

## Constitution Check

| Principle | Verdict |
|---|---|
| I. Design before code | Implements ADR-020 by number; commits cite it. |
| II. Strict subset, loud failures | The feature adds errors, drops nothing. Without `--strict` nothing changes. |
| III. Identity is preserved | Uses ADR-001 identity rules across inputs; no new identity source. |
| IV. Round-trip | Not touched. |
| V. Public interfaces only | No new Relate dependency. |
| VI. Test-first | Tasks put each test before the code it covers. |

No deviations. One departure from the spec is recorded below in Design decisions.

## Design decisions

1. **Join per-file plans, do not change the profile.** `read::read` already yields a `LoadPlan` with each node's key, `defined` flag and span and each relationship's key, type, endpoint node indexes, `defined` flag and span. The set check consumes those plans. Per-file diagnostics are kept except `id.reference-only` (replaced by the set rules) and `id.rel-never-defined` (decided after joining, ADR-020 section 2.2).
2. **A new module, `src/strict.rs`**, holds `check_set`, its input and report types and the join. `lib.rs` re-exports them. `check` is not modified.
3. **Cross-file diagnostics name the other file in the message** (`name:line:col`). `Diagnostic::related` holds spans of the same source only, so it is not used across files.
4. **Directory expansion lives in the command** (`src/main.rs`), not the library: it is file-system policy (order, dot-entries, symlinks). The library takes already-read inputs.
5. **Usage errors for identity-property options with `--strict`** are checked in the command; the library function refuses the same settings with an error value, so a library caller cannot reach the unspecified case.
6. **Departure from spec FR-010: no conformance-collection kind.** The conformance collection (ADR-015) has one case form per file; a multi-input case needs a new kind and changes the Python and TypeScript runners. That is an amendment to ADR-015 and belongs with the package follow-up. The strict cases are Rust tests over fixture directories (`tests/fixtures/strict/<case>/`) until then, and the spec is amended to say so.
7. **The harness is a shell script with scenario data files** (`scripts/merge-scenarios/`), per the plan note. Scenarios are small gram files per case (`base.gram`, `ours.gram`, `theirs.gram`) written as complete file contents, so the harness has no graph-editing logic. The graph form is a parameter: a directory of scenario files per form (`forms/export/` first).

## Project Structure

```text
src/strict.rs                      # check_set, SetReport, the join
src/lib.rs                         # re-export
src/diagnostics.rs                 # two new codes in `code` and ALL
src/main.rs                        # --strict, --require-ids, directory expansion, usage errors
tests/strict.rs                    # library cases over tests/fixtures/strict/
tests/fixtures/strict/<case>/      # input files and expected.txt
tests/cli.rs                       # command cases (exit status, order, usage errors)
tests/perf.rs                      # ignored: 100,000 elements across files
scripts/merge-scenarios/           # run.sh, README.md, forms/export/<scenario>/{base,ours,theirs}.gram, expected.txt
demos/08-merge-check/              # README.md, run.sh, expected.txt
docs/supported-gram.md             # table rows for the two codes; strict section
docs/quickstart.md                 # one paragraph on --strict
demos/README.md, CLAUDE.md         # demo row; command line
```

## Phase 0 and 1 artifacts

[research.md](research.md), [data-model.md](data-model.md), [contracts/strict-check.md](contracts/strict-check.md), [quickstart.md](quickstart.md).

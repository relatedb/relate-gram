---
id: ADR-017
title: The Python Package
status: accepted
amended: 2026-12-08
rfcs: [RFC-005]
created: 2026-12-08
---

# ADR-017: The Python Package

## 1. Context

A Python program that already holds a Relate connection (`relate.connect(":memory:")`, from the `relate-db` package) cannot load a gram file into it today: the Rust library takes a connection from the Rust `relate` crate, and the `relate` command opens its own database. Frameworks that serve gram to a web page (an Astro or Next.js site, a notebook) want the same thing from their own language.

The pieces for a package that reads gram and writes Cypher now exist in Python. `gram-frame` 0.1.8 is a wheel (Python 3.10 and later, tested here on 3.14) that returns the frame, a table of elements with typed `gram_value` properties, and diagnostics with byte offsets. `relate-db` 1.5.0 offers a DB-API connection with transactions, temporal values, points and a `Vector` type. The conformance collection of 215 cases (ADR-015) lives in this repository, and its runners need only the vocabulary and probes it already defines. SPIKE-009 loaded a graph into a held in-memory connection through these two packages in about 25 lines.

One gap bounds the first release. The binding returns rows and diagnostics but not gram-frame's provenance (spans of arrows, arrays and tags) or the diagnostic fields `related`, `focus_span` and `dropped`. The Rust profile reads these to report relate-gram's own rejections at an exact line and column, and the fixer is built on them. The request is gram-data/gram-frame#21.

## 2. Decision

### 2.1 A package in this repository, named `relate-gram`

The package lives under `python/` here, beside the collection it is tested against (ADR-015 section 2.1), and publishes on PyPI as `relate-gram`, imported as `relate_gram`. It depends on `gram-frame`, `gram-value` and `relate-db`, and needs Python 3.10 or later. It contains no compiled code of its own.

### 2.2 A library first, taking the connection the program holds

The first release offers `check(text, settings)`, `load(connection, text, settings)`, `export(connection, settings)` and `normalize(text)`, with the semantics, settings, report and diagnostics of the Rust library (ADR-001 to ADR-014 apply unchanged). `load` runs in one transaction on the connection it is given, and is refused inside an open one, as the Rust library refuses. A command-line tool and `fix` come after the first release (2.5).

### 2.3 The Relate profile is written in Python over the frame

The package ports `src/profile.rs`, `load.rs` and `export.rs` to Python: classify each row, apply the strictness rule, build a load plan, run the Cypher through a cursor, and export through Cypher. It has no reader of its own. A tagged value is typed with the same nine tags as the Rust loader (ADR-011), and `embedding` becomes a `Vector` (ADR-014). The port reads the frame the way the binding's documentation requires: members as a graph walked with a visited set.

### 2.4 It runs the collection and declares what it skips

A runner in `python/tests` reads the cases through `gram-frame` (as the Rust runner does, ADR-016 section 2.5), applies the capability probes of ADR-015 section 2.6 over a `relate-db` connection, runs both flag passes, and writes `conformance-results.gram`. A case whose positions need provenance is a known failure naming gram-data/gram-frame#21, so it still runs and an unexpected pass fails the build. The package declares `check`, `load` and `export` as its capabilities and not `fix`. Cases that need a Relate type the package cannot express are `not-applicable` by capability, never approximated.

### 2.5 Provenance unlocks the rest, by a pin bump

When the binding returns provenance, the package pins that version of `gram-frame` exactly (the rule of ADR-016 section 2.4), the position-dependent cases move from known failures to passing, and `fix` is ported over the same provenance the Rust fixer reads. Until then diagnostics from the profile carry the best position the frame gives, and the documentation lists the skipped cases generated from the results file.

### 2.6 Versions

The package versions independently of the Rust crate. Its README and the results file state the collection version it passes, and a collection change that adds or changes a case is a behavior change that both implementations must follow before they claim that version.

### 2.7 Amendment (2026-12-08): a lexical scan stands in for provenance the frame does not expose

Writing the profile showed that the missing provenance is more than positions. From rows and diagnostics alone the frame cannot show the arrow form, so `(a)--(b)`, `(a)<-->(b)` and `(a)==>(b)` cannot be rejected; it cannot show `::`, which `(a::L)` and `{k:: 1}` need; it reads the octal `010` as 8, a silent change of value; and it cannot tell a subject pattern from a two-hop relationship. A package that accepted those would break the strictness rule, which is the tool's reason to exist. With the scan off, 10 of 108 checked cases differ in the codes they report and 66 more in position only.

The package therefore carries `scan.py`, a lexical pass over the text that finds arrows, subject patterns, annotations, `::`, octals, node mentions and record entries, behind the module switch `profile.USE_SOURCE_SCAN`, on by default. It is a stopgap, not a reader: it supplies only what the frame lacks, and when gram-data/gram-frame#21 lands the scan and every use of it are deleted and the pin is bumped (section 2.5). Section 3.3 still holds for everything else: values, labels, identity and structure come from the frame. The known-failures list for position-dependent cases (section 2.4) is therefore empty for the cases the scan covers, and the switch off reproduces the pure-frame behaviour for measuring what #21 removes.

## 3. Alternatives Considered

3.1. **Wrap the `relate-gram` command.** Rejected: the command opens its own database, which Relate refuses while the program holds a connection, and it cannot use an in-memory database.

3.2. **Bind the Rust crate with PyO3.** Rejected: the crate works on a connection from the Rust `relate` crate, and the `relate-db` package is a separate build of the engine that gives it no handle to share. Passing every statement and value across the boundary by callbacks changes the library's interface and adds a conversion for each Relate type.

3.3. **Read gram with tree-sitter-gram and write a lowering in Python.** Rejected: gram-frame publishes that layer for Python, built from the same Rust library as the Rust implementation, so a second lowering would repeat what ADR-016 removed from Rust.

3.4. **A separate repository.** Rejected for now: the collection, its vocabulary and its Rust runner are here, and a case and both implementations change in one commit. A package that outgrows this can move; the collection is addressed by version.

3.5. **Wait for provenance before starting.** Rejected: `check`, `load` and `export` do not need it, and they are the case the Python program in the context asks for. The cost is a list of known failures, stated openly and shrinking when gram-frame#21 lands.

3.6. **Split at the statement boundary** (RFC-005 5.3.5). Not chosen: it needs a planner that every language can reach, and the frame at the boundary is now available in each language, which gives the same single reader without a second runtime.

## 4. Consequences

- The profile, loader and exporter exist twice, in Rust and in Python, about 2,700 lines in Rust today; the collection is what keeps them in agreement. TypeScript, which follows, will be a third copy of the same logic over `@gram-data/frame` and `@relate/relate`, and a shared structure here lowers its cost.
- Until gram-data/gram-frame#21 lands the package carries a lexical scan for what the frame does not expose (section 2.7), which can misread text that the real grammar reads differently, and it cannot fix a file.
- The package depends on three compiled packages (`gram-frame`, `gram-value`, `relate-db`) that publish prebuilt wheels; it adds none of its own.
- A release process for PyPI joins `RELEASING.md`.
- RFC-005 questions 7.6 (independent versions) and 7.7 (`check`, `load`, `export` and `normalize` first, then `fix`) are answered here; the browser (7.2) and 16-bit vectors without environment access (7.1) stay open.

## 5. Related

- RFCs: RFC-005
- ADR-015 (the collection), ADR-016 (gram-frame), SPIKE-009 (the probe), gram-data/gram-frame#21

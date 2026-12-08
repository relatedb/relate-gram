---
id: SPIKE-009
title: Python and Node Ports on the gram-frame Bindings
status: done
rfcs: [RFC-005]
created: 2026-12-08
---

# SPIKE-009: Python and Node Ports on the gram-frame Bindings

## 1. Question

RFC-005 7.9 asked whether the Python and TypeScript packages should start on tree-sitter-gram or wait for a shared reader. gram-frame 0.1.8 publishes one: a `gram-frame` wheel on PyPI and `@gram-data/frame` on npm. Can a package in each language read gram through those bindings, hand the result to the language's Relate package, and reach the behavior `relate-gram` has today? If not, what does the binding lack?

## 2. Method

Install the published packages in a clean environment (Python 3.14.5 with `gram-frame` 0.1.8, `relate-db` 1.5.0 and `gram-value`; Node 24.14 with `@gram-data/frame` 0.1.8 and `@relate/relate`). Lower sample gram, read the fields each binding returns, and compare them with what the Rust profile (`src/profile.rs`) and the fixer (`src/fix_frame.rs`) read from the library. Write a small Python loader (`probe/load.py`, about 25 lines) that creates nodes and relationships from the rows on an in-memory connection the program holds.

## 3. Time-box

Half a day.

## 4. Findings

- **Both stacks install and run.** The wheel runs on Python 3.14, the version pattern-rs's packages excluded (SPIKE-006, ADR-015). The npm package runs on Node 24 with a `node:wasi` experimental warning. `relate-db` 1.5.0 and `@relate/relate` import and connect. (The RFC cites `relate-db` 1.0.2; 1.5.0 is current.) This answers RFC-005 7.3 for these packages: prebuilt wheels and a WebAssembly module, no compiler on the user's machine.
- **A loader on a held connection works.** `probe/load.py` loads a graph into `relate.connect(":memory:")` in one transaction, and a second load of the same text onto the same connection runs. A duplicate definition is refused from gram-frame's own diagnostic, before any statement runs. This is the case RFC-005 section 2 opens with.
- **The bindings return less than the Rust library.** Python: `lower(text)` returns `(rows, diagnostics)`; a row is `(id, labels, props, members)` and a diagnostic is `(code, severity, start, end, line, column, help)`. The npm package returns the same fields. Nothing of the Rust `Provenance` is exposed: no row spans, arrow tokens, id spans, tag spans, `mentions`, `record_span`, `string_spans`, or the diagnostic's `related`, `focus_span` and `dropped`.
- **What relate-gram needs that is missing.** The Rust profile reads provenance at six sites and maps `focus_span`, `related` and `dropped` for its error positions. Rejections such as `rel.no-type` and `rel.undirected` are reported at the arrow; `value.array-mixed` at the array. The fixer is built on provenance entirely (arrows, tag spans, array items, string spans). Without provenance a port can check gram-frame's own diagnostics and load, but cannot report relate-gram's positions, so it fails the reject cases that name a line and column, and it cannot fix.
- **Rows are not in source order, and `members` is a graph.** The sample's relationship row comes before its two endpoint rows. A port walks `members` with a visited set (the packages' READMEs say so).
- **Value types.** `gram_value` values map to Python scalars in a few lines; a tagged value (`date`, `embedding`) needs the typed handling relate-gram's `typed` module has. The probe does not do it.

## 5. Conclusion

Do not wait for anything else: the semantic layer exists in both languages. A port can start now at the `check`, `load` and `export` level. It can pass the `load` and `export` cases and the `reject` cases whose positions gram-frame's diagnostics already carry; the rest wait for one upstream change.

The change: the bindings should return provenance (row spans, arrows, tag spans, array items, `mentions`, `record_span`, `string_spans`) and the diagnostic's `related`, `focus_span` and `dropped`, in the shape the Rust library has. With it, each port is the profile and the Cypher loader and exporter written in its language, and the fixer follows. This is an ask of gram-frame, which is not ours to file; a draft is in `design/notes/2026-12-08-gram-frame-provenance-in-bindings.md`.

Text for RFC-005: 7.9 is answered (start now on the bindings, provenance is the one dependency); 7.3 is answered for the gram-frame and Relate packages; section 5.5's description of the reader is out of date.

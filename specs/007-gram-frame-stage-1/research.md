# Research: Reading Gram Through gram-frame (Stage 1)

Findings from building the stage, each decided against ADR-016.

1. **A frame row does not say whether Relate calls the element defined.** gram-frame stores `(a {})` and `(a)` as the same row, and a standalone `(a)` is a node row, not a reference. Relate's definition is labels or a record (ADR-001 section 2.3). The profile reads the element's text for a record after the identifier, skipping comments. A row for a node written only as a bare reference is not defined.
2. **gram-frame drops an element it cannot lower.** A tagged string whose tag gram-value rejects (a tag spelled `true`) removes the whole element, with an `invalid-value` diagnostic; a repeated key removes the element too. Before, the first loaded as a dropped tag with a warning. The profile reports the value as `construct.unsupported` at the value, so nothing is accepted silently (Constitution II). This is a narrowing; it is recorded in `docs/supported-gram.md`, and gram-frame is asked whether tags spelled like keywords should lower (an upstream question, not a blocker).
3. **Properties come in source order from provenance, not from the frame.** A frame's properties iterate in key order; provenance keeps the author's order, which the loader needs.
4. **Endpoints run from source to target.** For a left arrow gram-frame lists the target first; the profile keeps that order, and uses the arrow's direction only to find which node was written first.
5. **Node order.** Rows are not in order of first appearance (a node referenced before its definition sits at the definition). The plan orders nodes by their first appearance, from the hops that name them.
6. **A relationship that names itself as an endpoint is dropped by gram-frame** with a `containment-cycle`; the profile reports it as `id.kind-conflict` with the first use at the hop's left end.
7. **The benchmark panic was a bug in the benchmark.** `benches/load_export.rs` wrote points as WKT (`SRID=7203;POINT(x y)`); the `point` tag takes `SRID=n;x y`, so the loader correctly reported `value.tag-content`. Fixed in the benchmark; typed load of 10,000 elements takes 226 ms and export 135 ms. It was on `main` too, from the typed-tags work.

## Timings

Release mode, same machine, before (`main`) and after:

| Case | Before | After |
|---|---|---|
| 10,000 elements, load / export (bench, plain) | 121 ms / 104 ms | 130 ms / 102 ms |
| 10,000 elements, alternating, load / export | 558 ms / 102 ms | 573 ms / 110 ms |
| 50,000 elements, alternating, load | 2.9 s | 2.9 s |
| `tests/perf.rs`, 5000 + 5000 alternating, load | 599 ms | 710 ms |

All are far below the 10 seconds of SC-006.

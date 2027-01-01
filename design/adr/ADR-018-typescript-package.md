---
id: ADR-018
title: The TypeScript Package
status: accepted
rfcs: [RFC-005]
created: 2026-12-08
---

# ADR-018: The TypeScript Package

> Amended 2027-01-01 (while implementing ADR-025): `normalize` is removed from the package. It is a command of the Rust crate; see design/notes/2027-01-01-composition-in-the-packages.md. The `tags` setting is removed (ADR-025).

## 1. Context

A server-side JavaScript program that holds a Relate connection (`Database.open(":memory:").connect()` from `@relate/relate`) cannot load a gram file into it today. Web frameworks that render from a graph at build time or per request (an Astro site, a Next.js route or server component) are the programs that want to: they already hold the connection and want gram as the source and the export format. The Python package (ADR-017) answers the same need for Python; this ADR decides the TypeScript counterpart.

The pieces exist. `@gram-data/frame` 0.1.9 is the gram-frame library compiled to WebAssembly (Node 22.18 or later, ES modules, type declarations). Besides `lower`, it offers `lowerWithProvenance`, which returns the frame, the diagnostics (with `focusSpan`, `related` and `dropped`) and the provenance: spans for rows, keys, values, tags and arrays, the arrow's family and direction, and each key's separator (gram-data/gram-frame#21, shipped in 0.1.9). `@gram-data/value` 0.2.0 holds the property values. `@relate/relate` 1.5.0 is Relate's Node.js client over the engine's C interface: `query` is synchronous (`queryAsync` runs on a worker thread), parameters bind from plain values, `bigint` and typed classes, and `begin`, `commit` and `rollback` bound an explicit transaction. It has no accessor for transaction state, but `begin()` inside a transaction throws "already in a transaction". It is a native module with no browser build, so a package built on it runs in Node, not in a page or an edge runtime; the browser (RFC-005 7.2) is a separate question.

Everything ADR-017 decided about the Python package applies by the same reasoning: the behavior is the Rust library's, the collection of ADR-015 is the contract, and the profile, loader and exporter are written again in the host language over the frame. The Python package is the nearer reference than the Rust crate, because it is already written over a frame in a host language and tested by the collection. It is moving from the stopgap of ADR-017 section 2.7 (a lexical scan, written while the binding had no provenance) to the provenance of 0.1.9, so the TypeScript package starts on provenance and has no scan.

## 2. Decision

### 2.1 A package in this repository, named `relate-gram`

The package lives under `typescript/` and publishes on npm as `@relate/contrib-gram` in the `@relate` organization; `contrib` marks it as a contributed package outside the primary distribution (`@relate/relate`, `@relate/relate-wasm`). The unscoped name `relate-gram` was the first choice and was not used. It is ES modules with type declarations, needs Node 22.18 or later (the range of `@gram-data/frame`), depends on `@gram-data/frame` (exact pin while it is 0.x, the rule of ADR-016 section 2.4) and `@gram-data/value`, and has `@relate/relate` as a peer dependency, so the program's own copy of the client and the package share one engine. It has no compiled code of its own.

### 2.2 The same operations, synchronous over the held connection

The first release offers `check`, `load`, `export` and `normalize` with the semantics, settings, report and diagnostics of the Rust library and the Python package, and `fix` and a command line tool later. `load` and `export` take the connection the program holds and are synchronous, as the client's `query` is; only loading the WebAssembly module is asynchronous, once, in an `init()` that returns the object with the operations. `load` runs in one transaction and is refused inside an open one: it begins with `begin()`, and the client's "already in a transaction" error becomes `load.in-transaction`, so no private accessor is needed.

### 2.3 The profile is written in TypeScript over the frame and its provenance

The profile, loader and exporter are ported from the Rust crate, with the Python package as a second reference, with the nine typed tags of ADR-011 and the `embedding` tag as a client vector (ADR-014). The profile reads provenance as the Rust profile does (arrow form, key separator, value node kind, spans), so rejections carry the positions of the collection's cases, and no lexical scan is written. The fixer reads the same provenance and joins in a later release (section 2.2).

### 2.4 It runs the collection

A runner in `typescript/test/` reads the collection through `@gram-data/frame`, applies the capability probes of ADR-015 section 2.6 over a `@relate/relate` connection, runs both passes of the 16-bit flag (the flag is process-wide and read at first connection, so the second pass is a child process), applies known failures, and writes `conformance-results.gram`. The package declares `check`, `load` and `export`, not `fix`. A case the client cannot express is `not-applicable` by capability or a named known failure, never approximated.

### 2.5 Versions

Independent of the crate and of the Python package; the README and the results file state the collection version passed.

## 3. Alternatives Considered

3.1. **Wrap the `relate-gram` command.** Rejected for the reason of ADR-017 section 3.1: the command opens its own database, which Relate refuses while the program holds a connection, and it cannot use an in-memory database.

3.2. **Compile the Rust crate to WebAssembly and call it from Node.** Rejected: the crate needs a connection on the other side of the boundary, and the engine the program holds is the native client's, so every statement and value would cross the boundary by callback.

3.3. **Port the Rust crate directly instead of the Python package.** Not chosen: the Python port already adapts the profile to the frame's limits and is tested by the same collection, so it is the shorter path; the Rust crate remains the specification where they differ.

3.4. **Support the browser and edge runtimes.** Rejected for the first release: `@relate/relate` is native. A browser package depends on Relate's WebAssembly build, which accepts parameters only as JSON and has no explicit transactions (RFC-005 7.2).

3.5. **Asynchronous operations.** Not chosen: the client's `query` is synchronous and in-process, and a synchronous `load` keeps the transaction one unbroken sequence. A caller who must not block runs it in a worker.

3.6. **Start before provenance, with a lexical scan.** Rejected: it was the Python package's stopgap (ADR-017 section 2.7), and 0.1.9 makes it unnecessary.

## 4. Consequences

- The profile, loader and exporter now exist three times (Rust, Python, TypeScript); the collection keeps them in agreement, and a change to behavior is a case first.
- The package pins `@gram-data/frame` exactly at a release that has `lowerWithProvenance` (0.1.9 or later), and a bump is a deliberate change with the suite rerun (ADR-016 section 2.4).
- The package runs only in Node 22.18 or later on a platform `@relate/relate` supports; Astro and Next.js use it server-side (build, API route, server component) and not in an edge runtime.
- A release process for npm joins `RELEASING.md`.
- RFC-005 questions 7.6 and 7.7 are answered for TypeScript as for Python (ADR-017); 7.2 (the browser) and 7.1 (16-bit vectors without environment access) stay open.

## 5. Related

- RFCs: RFC-005
- ADR-015 (the collection), ADR-016 (gram-frame), ADR-017 (the Python package), SPIKE-009, gram-data/gram-frame#21 (shipped in 0.1.9)

---
id: ADR-018
title: The TypeScript Package
status: proposed
rfcs: [RFC-005]
created: 2026-12-08
---

# ADR-018: The TypeScript Package

## 1. Context

A server-side JavaScript program that holds a Relate connection (`Database.open(":memory:").connect()` from `@relate/relate`) cannot load a gram file into it today. Web frameworks that render from a graph at build time or per request (an Astro site, a Next.js route or server component) are the programs that want to: they already hold the connection and want gram as the source and the export format. The Python package (ADR-017) answers the same need for Python; this ADR decides the TypeScript counterpart.

The pieces exist. `@gram-data/frame` 0.1.8 is the gram-frame library compiled to WebAssembly (Node 22.18 or later, ES modules, type declarations); it returns the frame and diagnostics exactly as the Python wheel does, and has the same gap: no provenance (gram-data/gram-frame#21). `@gram-data/value` 0.2.0 holds the property values. `@relate/relate` 1.5.0 is Relate's Node.js client over the engine's C interface: `query` is synchronous (`queryAsync` runs on a worker thread), parameters bind from plain values, `bigint` and typed classes, and `begin`, `commit` and `rollback` bound an explicit transaction. It has no accessor for transaction state, but `begin()` inside a transaction throws "already in a transaction". It is a native module with no browser build, so a package built on it runs in Node, not in a page or an edge runtime; the browser (RFC-005 7.2) is a separate question.

Everything ADR-017 decided about the Python package applies by the same reasoning: the behavior is the Rust library's, the collection of ADR-015 is the contract, and the profile, loader and exporter are written again in the host language over the frame. The Python package is the nearer reference than the Rust crate, because it already adapts the profile to a frame without provenance, including the lexical scan of ADR-017 section 2.7.

## 2. Decision

### 2.1 A package in this repository, named `relate-gram`

The package lives under `typescript/` and publishes on npm as `relate-gram` (the name is free; a scope such as `@relate` is the owners' to grant). It is ES modules with type declarations, needs Node 22.18 or later (the range of `@gram-data/frame`), depends on `@gram-data/frame` (exact pin while it is 0.x, the rule of ADR-016 section 2.4) and `@gram-data/value`, and has `@relate/relate` as a peer dependency, so the program's own copy of the client and the package share one engine. It has no compiled code of its own.

### 2.2 The same operations, synchronous over the held connection

The first release offers `check`, `load`, `export` and `normalize` with the semantics, settings, report and diagnostics of the Rust library and the Python package, and `fix` and a command line tool later. `load` and `export` take the connection the program holds and are synchronous, as the client's `query` is; only loading the WebAssembly module is asynchronous, once, in an `init()` that returns the object with the operations. `load` runs in one transaction and is refused inside an open one: it begins with `begin()`, and the client's "already in a transaction" error becomes `load.in-transaction`, so no private accessor is needed.

### 2.3 The profile is written in TypeScript over the frame, with the same stopgap

The profile, loader and exporter are ported from the Python package (which is ported from the Rust crate), with the nine typed tags of ADR-011 and the `embedding` tag as a client vector (ADR-014). Until the binding carries provenance, the same lexical scan stands in for what the frame does not expose (arrow forms, `::`, octal literals, subject patterns; ADR-017 section 2.7), behind a switch, and is deleted with the pin bump that brings provenance.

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

3.6. **Wait for provenance.** Rejected, as in ADR-017 section 3.5.

## 4. Consequences

- The profile, loader and exporter now exist three times (Rust, Python, TypeScript); the collection keeps them in agreement, and a change to behavior is a case first.
- The lexical scan is written a second time and deleted a second time when gram-data/gram-frame#21 lands.
- The package runs only in Node 22.18 or later on a platform `@relate/relate` supports; Astro and Next.js use it server-side (build, API route, server component) and not in an edge runtime.
- A release process for npm joins `RELEASING.md`.
- RFC-005 questions 7.6 and 7.7 are answered for TypeScript as for Python (ADR-017); 7.2 (the browser) and 7.1 (16-bit vectors without environment access) stay open.

## 5. Related

- RFCs: RFC-005
- ADR-015 (the collection), ADR-016 (gram-frame), ADR-017 (the Python package), SPIKE-009, gram-data/gram-frame#21

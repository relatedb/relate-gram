# Feature Specification: The annotations Extension in the Rust Crate

**Feature Branch**: `annotations-spec`

**Created**: 2026-12-08

**Status**: Draft

**Input**: User description: "implement ADR-019 (accepted): the opt-in `annotations` extension for the Rust crate and the relate-gram command: the extension set on the load and export settings and a repeatable `--extension` option; annotation rows (either spelling) read into the load plan; the load-time target check; export classification, the export-time check and the bracket spelling; the diagnostics and report counts; the docs; conformance cases for the extension, run by the Rust runner only."

This specification implements ADR-019 (accepted) in the Rust crate and the `relate-gram` command. It names the sections of ADR-019 that decide each behavior and does not restate them; where they differ, ADR-019 wins. With no extension named, nothing a user can observe changes (ADR-019 section 2.1, constitution principle II). The Python and TypeScript packages, gramdoc, the `patterns` extension (the bracket spelling of arity 0 and 2) and nested annotations (ADR-019 section 3.9) are out of scope. The conformance collection gains cases and one setting; the other two runners skip them until their own specs.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - A file with annotations loads as relationships (Priority: P1)

A person whose gram file uses annotations (`@k(42) (b)`, `[me:Thinks {k: 42} | (b)]`, an annotation of a relationship) names the `annotations` extension and loads the file. Each annotation becomes the relationship ADR-019 sections 2.2 and 2.3 describe, and a Cypher query returns it.

**Why this priority**: this is the capability the ADR exists for; everything else supports or checks it.

**Independent Test**: `load` cases in the conformance collection with the extension set, each giving the loaded graph as `expected.gram`.

**Acceptance Scenarios**:

1. **Given** an annotation of a node in either spelling, with and without a label, an identifier and a record, **When** it loads with the extension on, **Then** the graph holds the self-relationship of ADR-019 section 2.3 with the type, `@id` and properties it fixes.
2. **Given** an annotation of a relationship that has an identifier, **When** it loads, **Then** the graph holds the parallel relationship carrying `@of` with the target's identity (section 2.3), also when the target is identified by the configured identity property.
3. **Given** stacked annotations (`@k1(42) @k2(37) (b)`), **When** it loads, **Then** one annotation with both keys is stored.
4. **Given** an annotation whose target is a reference defined later in the file, **When** it loads, **Then** it resolves as any reference does (section 2.2).
5. **Given** an annotation of a self-loop relationship, and of a relationship whose type starts with `@`, **When** each loads, **Then** the annotation is a relationship annotation (sections 2.3 and 2.4).
6. **Given** a database that already holds the annotated relationship, **When** a file of annotations loads, **Then** the annotations attach to it (section 2.4).
7. **Given** the same file loaded twice, **When** its annotations have identifiers, **Then** the second load updates them; **When** they have none, **Then** the stored annotation with the same target and type is updated in place and no anonymous warning is raised; two such annotations in one file are `annotation.duplicate` (section 2.3).

---

### User Story 2 - Problems with annotations are reported where they are (Priority: P1)

A person whose file has a nested annotation, an annotation with two labels, an annotation of a path, an annotation of an anonymous relationship, or an annotation of a relationship that exists nowhere gets a located error that names the problem. Without the extension, the existing annotation error also names the extension that would accept it.

**Why this priority**: a loader that accepts a new construct has to refuse the malformed ones as loudly as the strict subset does (constitution principle II).

**Independent Test**: `reject` cases with the extension set, one per code, and the existing annotation `reject` cases with an empty set.

**Acceptance Scenarios**:

1. **Given** each of `annotation.nested`, `annotation.labels`, `annotation.target`, `annotation.anonymous-target`, `annotation.missing-target` and `annotation.duplicate`, **When** a file triggers it, **Then** the load fails with that code at the position the case fixes and writes nothing (ADR-019 sections 2.2, 2.3, 2.4 and 2.7).
2. **Given** an annotation in a file loaded with no extension, **When** it loads, **Then** it fails with `construct.annotation` or `construct.subject-pattern` as today, and the help names `annotations` (section 2.6).
3. **Given** an annotation whose record has an `@`-prefixed key, **When** it loads, **Then** it fails as every such key does (ADR-001 section 2.8).
4. **Given** an unknown extension name, **When** any command or setting names it, **Then** the error is `extension.unknown` and lists the known names (section 2.1).

---

### User Story 3 - Annotations export back and are checked (Priority: P1)

A person who exports a database that holds annotations gets them back as annotations in the bracket spelling, in the order ADR-019 section 2.5 gives, and a reload of that file stores the same relationships and properties. An export refuses to guess when an annotation's link no longer holds.

**Why this priority**: constitution principle IV (round-trip fidelity) applies to every accepted construct.

**Independent Test**: `load` cases with `exported.txt`, `export` cases from `start.cypher` (including graphs built in Cypher), and a round-trip test that reloads the export.

**Acceptance Scenarios**:

1. **Given** annotations on nodes and on relationships, **When** the database exports with the extension on, **Then** each is written after all nodes and relationships as `[id:Label {k: v} | target]` (section 2.5), and the result reloads to the same relationships and properties up to generated identifiers.
2. **Given** a self-loop of an `@` type made in Cypher, **When** it exports with the extension on, **Then** it is written as an annotation (sections 2.4 and 2.5).
3. **Given** a relationship annotation whose target was deleted or whose endpoints no longer match, **When** the database exports, **Then** the export fails and lists each offender (section 2.4), and the same when the export settings lack the identity the load used.
4. **Given** `@of` on a self-loop, or on a relationship whose type does not start with `@`, **When** it exports, **Then** the error is `annotation.invalid` (section 2.4).
5. **Given** the extension off, **When** a database with node annotations exports, **Then** they are ordinary relationships with a quoted type; **When** it holds relationship annotations, **Then** the export fails and names the extension (section 2.6).

---

### User Story 4 - The extension is chosen by setting and by option (Priority: P2)

A library user names extensions in the load and export settings, and a command-line user names them with a repeatable `--extension` option on the commands that read or write a graph. The set is empty unless named, and an empty set leaves every behavior as it is (ADR-019 section 2.1).

**Why this priority**: it is how the other stories are reached, but it adds no behavior of its own.

**Independent Test**: command-line tests in `tests/cli.rs`, settings tests, and the full conformance collection with an empty set.

**Acceptance Scenarios**:

1. **Given** `check`, `load`, `export` and `normalize`, **When** `--extension annotations` is passed (more than once is allowed), **Then** the extension is on for that run; `fix` takes no such option.
2. **Given** `check` with the extension, **When** a file has annotations, **Then** `check` reports the problems it can find without a database, and not `annotation.missing-target` for a target the database might hold.
3. **Given** every existing conformance case and Rust test, **When** they run with no extension, **Then** each passes with its expectation unedited.

---

### User Story 5 - The written rules say what is true (Priority: P3)

A reader of `docs/supported-gram.md`, the conformance README, ADR-015's pointer and `CLAUDE.md` finds the extension described where annotations were listed as rejected.

**Why this priority**: ADR-019 section 2.7 and the ADR's follow-up list call for it.

**Independent Test**: read the documents against the final behavior.

**Acceptance Scenarios**:

1. **Given** `docs/supported-gram.md`, **When** the spec is done, **Then** annotations move from the rejected table to an extension section with the codes of section 2.7, and the queries note (backticks, filtering by the `@` prefix) is present.
2. **Given** `conformance/README.md`, **When** the spec is done, **Then** it describes the `extensions` setting and the capability the cases require, and ADR-015's pointer is updated.
3. **Given** `CLAUDE.md`, **When** the spec is done, **Then** the Command section names `--extension`.

---

### Edge Cases

- An annotation whose member defines the node in place (`@k(1) (a {n: 1})`) defines the node once; a second definition is the existing error.
- An annotation whose identifier is also used for a node, or for a different relationship, is the existing kind-conflict or second-definition error (ADR-001 sections 2.2 and 2.4).
- A relationship only referenced and never defined, as an annotation's target, is the existing error (ADR-019 section 2.2).
- An annotation over a path, or over a pattern of more than one member, is `annotation.target`; the pattern's own rejection is not repeated.
- A load that fails writes nothing, as today, and the annotations of an earlier successful load stay.
- A relationship of type `@` made by a user, with the extension off, loads and exports as an ordinary relationship (section 2.3).
- A file with a syntax error is not read further, as today.
- A leading byte order mark and CRLF line endings behave as for any element; positions follow the existing rules.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The load and export settings MUST carry a set of extension names, empty by default, and an unknown name MUST be `extension.unknown` (ADR-019 section 2.1).
- **FR-002**: `check`, `load`, `export` and `normalize` MUST accept a repeatable `--extension <name>`; `fix` MUST NOT (ADR-019 sections 2.1 and 2.6).
- **FR-003**: With `annotations` on, the Relate profile MUST read every annotation row, in either spelling, into the load plan as ADR-019 sections 2.2 and 2.3 say, using gram-frame's annotation rows and provenance and no scan of the text of its own (ADR-016 section 2.3).
- **FR-004**: The loader MUST write annotations in the same transaction as the other elements, match them on reload as relationships (ADR-001 section 2.7), and check each `@of` target against the file and the database scan (ADR-019 section 2.4).
- **FR-005**: Export MUST classify, check and write annotations as ADR-019 sections 2.4 to 2.6 say, with the extension on and off.
- **FR-006**: The diagnostics MUST have the codes of ADR-019 section 2.7, each at the position the conformance case fixes, and the load report MUST list annotations written, split into those on nodes and on relationships.
- **FR-007**: With no extension, every existing conformance case and Rust test MUST pass with its expectation unedited, and an annotation error's help MUST name the extension (ADR-019 section 2.6).
- **FR-008**: The conformance collection MUST gain the `extensions` setting and cases for each acceptance scenario above; the collection's version MUST be raised, and the Python and TypeScript runners MUST skip these cases by a declared capability until their own specs (ADR-015).
- **FR-009**: `docs/supported-gram.md`, `conformance/README.md`, `CLAUDE.md` and ADR-015's pointer MUST be updated as User Story 5 says.
- **FR-010**: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `scripts/check-public-api.sh` and the performance test MUST pass, using only Relate's public items.
- **FR-011**: A property of gram-frame's rows or provenance that this feature needs and 0.1.9 lacks MUST be reported upstream with a failing case, and the loader MUST NOT keep its own reading of the text (ADR-016 section 2.3).

### Key Entities

- **Extension set**: the names a caller has turned on; `annotations` is the only one defined here.
- **Annotation**: a frame row of class `annotation`, with at most one label, whose one member is a node or a relationship (ADR-019 section 2.2).
- **Annotation relationship**: the relationship an annotation is stored as, typed `@` and its label (ADR-019 section 2.3).
- **Target identity**: the text in `@of`, the annotated relationship's `@id` or configured identity property value.
- **Conformance extension setting**: the `extensions` entry in a case's `settings`, and the capability a case requires so that runners without the feature skip it.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Every existing conformance case passes in both flag passes with none edited, and every Rust-only test passes unedited, with no extension named.
- **SC-002**: Each shape in ADR-019 sections 2.3 and 2.4 and each code of section 2.7 has at least one conformance case: node and relationship annotation, a self-loop target, an `@`-typed target, a target in the database, each error code, the three export outcomes, and export with the extension off.
- **SC-003**: For every annotation `load` case, the exported text reloads to the same relationships and properties up to generated identifiers.
- **SC-004**: A file of 10,000 elements and 10,000 annotations loads in under 10 seconds in release mode, and the load and export time of a file with no annotations changes by no more than 5 percent.
- **SC-005**: The Python and TypeScript conformance runs keep passing with the new cases skipped by the capability, and their case counts change only by the skipped cases.
- **SC-006**: `cargo test`, `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `scripts/check-public-api.sh` pass.

## Assumptions

- gram-frame 0.1.9 lowers annotations in both spellings to one row of class `annotation` with the member and spelling provenance ADR-019 section 1 describes; checked with its table command.
- `check` has no database, so it cannot find a target that exists only in one; it reports what the file alone decides.
- Extension names are lowercase words; `annotations` is the only one, and `gramdoc` and `patterns` are added by their own ADRs.
- The case-file `settings` header already carries lowerCamelCase keys (ADR-015); `extensions` is one more, and a runner that does not know a setting is told by the required capability, not by failing.
- The crate version rises at release time, not in this change; the constitution was amended to 2.7.0 when ADR-019 was accepted.
- Anonymous annotations are matched by target and type and are not counted by `load.anonymous` (ADR-019 section 2.3).
- The extension is experimental; the first release gathers feedback before the mapping is fixed.

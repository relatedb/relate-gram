# Feature Specification: The Python Package on gram-frame Provenance, and fix

**Feature Branch**: `python-provenance-and-fix`

**Created**: 2026-12-08

**Status**: Draft

**Input**: User description: "Do the Python follow-up first: pin gram-frame 0.1.9, replace the lexical scan with provenance, delete it, and port `fix`, as ADR-017 sections 2.5 and 2.7 describe."

This specification implements ADR-017 (accepted; sections 2.2, 2.5 and 2.7) and names the sections of ADR-017, ADR-010, ADR-015 and ADR-016 that decide each behavior; it does not restate them, and where they differ the ADR wins. gram-frame 0.1.9 returns provenance from `lower_with_provenance` (gram-data/gram-frame#21, closed). Out of scope: the TypeScript package (ADR-018), a command-line tool, any change to the Rust crate or to a case in `conformance/`.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Rejections are placed from provenance, and the scan is gone (Priority: P1)

A Python program's `check` and `load` report every rejection of the Rust library, with the same code and the same line, column and offset, from gram-frame's provenance. `scan.py` and its switch are deleted, and no case is a known failure for want of a position.

**Why this priority**: the scan is a stopgap that can misread text (ADR-017 section 2.7), and ADR-017 section 2.5 plans its deletion with this pin bump.

**Independent Test**: the `reject` and `load` cases in both flag passes, with `scan.py` removed; the package's own known-failures list stays at the one date-range entry.

**Acceptance Scenarios**:

1. **Given** each `reject` case, **When** it is checked, **Then** its codes and positions equal the case's, including the arrow forms, `::`, octal literals and subject patterns the scan used to find.
2. **Given** the diagnostics gram-frame returns with `focus_span`, `related` and `dropped`, **When** the profile maps them, **Then** a duplicate definition names its first definition and says node or relationship as the Rust profile does.
3. **Given** `src/relate_gram/`, **When** it is read, **Then** it contains no `scan.py` and no `USE_SOURCE_SCAN`, and reads gram only through `lower_with_provenance`.

---

### User Story 2 - A program fixes a rejected file (Priority: P1)

A Python program calls `fix(text, options)` and gets the repaired text, the list of fixes applied and the problems that remain, as the Rust `fix` command does (ADR-010): spelling, annotation markers, loader settings that the options carry, and an unchanged result for text that has nothing to fix.

**Why this priority**: it is the capability ADR-017 section 2.5 holds back until provenance exists, and the `fix` cases of the collection are the measure.

**Independent Test**: the 63 `fix` cases (`conformance/fix/`) pass, plus the fixed-point check of the Rust runner (a fixed text fixes to itself).

**Acceptance Scenarios**:

1. **Given** each `fix` case, **When** its `input.txt` is fixed with the case's options, **Then** the output equals `fixed.txt` byte for byte, and `Applied` and `Remaining` equal the case's nodes.
2. **Given** a fixed text, **When** it is fixed again, **Then** it is unchanged.
3. **Given** a multi-line string, a byte order mark or a CRLF file, **When** it is fixed, **Then** nothing inside the string is edited and offsets count as the Rust fixer's do.

---

### User Story 3 - The package states what is true (Priority: P3)

The README, ADR-017, the spec of the first release and the declared capabilities say that the package offers `fix`, reads provenance and has no scan.

**Independent Test**: `declared-capabilities.gram` no longer removes `fix`; `conformance-results.gram` has no `not-applicable` for a `fix` case; the docs name 0.1.9.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The package MUST pin `gram-frame==0.1.9` and read gram only through `lower_with_provenance` (ADR-017 sections 2.3, 2.5).
- **FR-002**: `scan.py` and `USE_SOURCE_SCAN` MUST be deleted, and every position MUST come from provenance or the frame's diagnostics.
- **FR-003**: The package MUST offer `fix(text, options=None)` with the model of ADR-010 and the options of the Rust fixer, returning a result with `text`, `applied` and `remaining`.
- **FR-004**: The package MUST declare `fix` and run the `fix` cases; no case in `conformance/` and no Rust source may change.
- **FR-005**: A position the provenance cannot supply MUST be reported to gram-data/gram-frame and listed as a known failure with its reason, never approximated.

## Success Criteria *(mandatory)*

- **SC-001**: Every applicable case of the collection passes in both passes, with `scan.py` deleted; the known-failures list holds at most the date-range entry.
- **SC-002**: The 63 `fix` cases pass and the fixed-point check holds.
- **SC-003**: `git diff main -- conformance/ src/` is empty and the Rust suite passes unchanged.

## Assumptions

- gram-frame 0.1.9's provenance holds the fields the Rust fixer reads (arrow span and form, tag spans, array items, string spans, id spans, `record_span`, `mentions`); gaps found are reported as in FR-005.

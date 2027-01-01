# Feature Specification: Gram profiles

**Feature Branch**: `020-gram-profiles`

**Created**: 2027-01-01

**Status**: Implemented

> Amended 2027-01-01: `normalize` is removed from the Python and TypeScript packages. FR-005 and SC-003 apply to `normalize` in the Rust crate only, and the packages declare the `normalize` capability unsupported.

**Input**: User description: "Implement ADR-025 (gram profiles), accepted: quoted-or-tagged data strings, known value and text tags, normalize accepting any valid gram (with --strip-comments), fix changes, one escape rule, in Rust, Python and TypeScript"

This specification implements ADR-025, which decides what each command accepts and what the accepted
text means. Section numbers below (for example "ADR-025 2.3") refer to it; it wins where the two differ.
"Data file" means a gram file meant to pass `check`. The three implementations are the Rust command and
library, the Python package and the TypeScript package.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - One spelling, one meaning (Priority: P1)

Someone keeping a graph in data files needs each string and each tag to read one way. A bare word or
an untagged backticked string is refused, and so is a tag that is not on the known list, so a
misspelled type name no longer loads as a string.

**Why this priority**: it is the rule the rest of the feature serves.

**Independent Test**: `check` the fixtures of `demos/15-gram-profiles` and read the diagnostics.

**Acceptance Scenarios**:

1. **Given** a file holding `city: London`, **When** it is checked, **Then** it fails with `value.string-unquoted` at the value.
2. **Given** a file holding ``city: `London` `` or an untagged fence, **When** it is checked, **Then** it fails with `value.string-backticked`.
3. **Given** ``born: Date`2024-01-15` ``, **When** it is checked, **Then** it fails with `value.tag-unknown`, which names the tag and lists the known ones.
4. **Given** ``bio: md`# Ada` ``, **When** it is checked, **Then** nothing is reported; **When** it is loaded, **Then** the string is stored and `value.tag-dropped` says the tag is not kept.
5. **Given** a string holding a quote, a backslash, a newline or a backtick, **When** any of the three implementations reads and writes it, **Then** all three read the same value from the result.

---

### User Story 2 - Convert an existing file (Priority: P1)

Someone whose files use the refused spellings, or who receives gram written by another tool, runs
`normalize` once and gets a data file that still looks like theirs: same statements, order, layout and
comments.

**Why this priority**: story 1 breaks existing files, so it cannot ship without a way to convert them.

**Independent Test**: normalize a file with bare and backticked strings, check the result, and compare the two.

**Acceptance Scenarios**:

1. **Given** a file with `city: London` and comments, **When** it is normalized, **Then** only the literal changes, to `"London"`.
2. **Given** that output, **When** it is normalized again, **Then** it is unchanged, and `check` accepts it.
3. **Given** a range, a measurement, a nested map, an unknown tag or an undirected arrow, **When** it is normalized, **Then** an error names the construct and its position, and nothing is written.
4. **Given** a directory of files, **When** it is normalized, **Then** they are written one after another under one header record (ADR-025 2.4).
5. **Given** a file with comments, **When** it is normalized with `--strip-comments`, **Then** no comment remains and no line is left holding only blanks where a comment was.

---

### User Story 3 - Repair in place (Priority: P2)

Someone fixing a data file that `check` refuses runs `fix`, which quotes the strings it finds and
leaves everything else, and does not turn into a converter.

**Why this priority**: `normalize` already converts; `fix` serves the author who wants the smallest edit.

**Independent Test**: run `fix` on a file with refused spellings and one unknown tag.

**Acceptance Scenarios**:

1. **Given** bare and backticked strings, **When** the file is fixed, **Then** each is quoted and no other byte changes.
2. **Given** an unknown tag, **When** the file is fixed, **Then** the tag stays and the error is reported (and annotated, as ADR-010 defines).
3. **Given** a script that passes `--tags` or `fix --format`, **When** it runs, **Then** it fails with a usage error that says what to use instead.

---

### User Story 4 - Written text is always data (Priority: P2)

Someone who exports, combines or names a graph gets text that `check` accepts and that holds the same
strings, with no further conversion.

**Why this priority**: a writer that emits refused spellings makes the tool reject its own output.

**Independent Test**: run every writing command on the conformance graphs and check each output.

**Acceptance Scenarios**:

1. **Given** a database with a string that looks like a bare word, **When** it is exported, **Then** the string is double-quoted.
2. **Given** two inputs where one value is ``md`x` `` and the other `"x"`, **When** they are merged, **Then** they are equal and the tag is kept.
3. **Given** a layout directory, **When** it is written, **Then** its root file is a data file too.

### Edge Cases

- `true` and `false` stay booleans; `"true"` stays a string; `True` is a bare word.
- The rule covers values only: backticked identifiers, labels, types and keys are still accepted.
- A refused spelling inside an array, an annotation (when the extension is on) or the header record is reported like any other.
- An array may mix plain and text-tagged strings; a value tag mixed with anything else is `value.array-mixed`.
- A string that holds a newline, written from a fence, round-trips with the newline.
- A file with a syntax error is reported as today; `normalize` and `fix` do not guess at it.
- `normalize` on a file that already passes `check` returns it byte for byte.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Every command that reads the data or storage profile (ADR-025 2.1) MUST apply the string rules of 2.2 and the tag list of 2.3, with the codes `value.string-unquoted`, `value.string-backticked` and `value.tag-unknown` at the position of the literal.
- **FR-002**: Text tags MUST behave as 2.3 says: not validated, equal to the untagged string, kept by commands that work on text, and reported by `load` when dropped.
- **FR-003**: The `--tags` option and the packages' `tags` setting MUST be removed.
- **FR-004**: Every writer MUST produce text that passes `check`: a literal produced anew is double-quoted, or tagged and inline (2.2).
- **FR-005**: The default form of `normalize` MUST follow 2.4, including its four rules, with no database, in all three implementations.
- **FR-006**: `normalize` MUST NOT accept the identity options; `--strip-comments` MUST work in the default form and, in Rust, the multiline form and the stream.
- **FR-007**: `fix` MUST follow the correction table of 2.5, in Rust and Python. It MUST NOT offer `--format`, and the `format.drift` message of `check` MUST point to `normalize`.
- **FR-008**: The three implementations MUST read and write literals by the one rule of 2.7, held by shared conformance cases.
- **FR-009**: Writers MUST keep comments as 2.8 says.
- **FR-010**: Every new or changed rule MUST be a conformance case that the implementations offering the command pass, written before the code it covers (Constitution VI).
- **FR-011**: The repository's own data files, fixtures, demos, expected outputs and user documentation MUST follow the new rules, and `docs/supported-gram.md` MUST list the profiles, string rules and tags.
- **FR-012**: The release notes MUST give the conversion steps for existing files and scripts (ADR-025 4).
- **FR-013**: Constitution II MUST be amended, since its documented exception (an unrecognized tag is dropped) is withdrawn; the amendment notes on the ADRs that ADR-025 4 lists MUST lose "not yet built" when the work ships.
- **FR-014**: `demos/15-gram-profiles` MUST gain the half that runs the tool on the same fixtures.

### Key Entities

- **Profile**: what a command accepts and what it means: input, data, storage or pattern.
- **Value tag**: a tag naming a database type; part of the value.
- **Text tag**: a tag naming the language of a string; not part of the value.
- **Mapping**: a conversion `normalize` applies to text outside the data profile.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: One `normalize` run converts every file in the repository that used only the two refused spellings, with no change other than those literals.
- **SC-002**: For every conformance input that `normalize` accepts, the output passes `check`, and a second run changes nothing.
- **SC-003**: For every conformance and demo input, the three implementations give the same `normalize` bytes and the same diagnostics.
- **SC-004**: Every string value reads back equal after export, load and export, in all three implementations.
- **SC-005**: The default `normalize` of 100,000 elements takes no more than 2.5 times `check` of the same text, and `check` and `load` stay within their existing limits.

## Assumptions

- The pattern profile, `match` and rule 2.6.1 are out of scope: RFC-010 is not yet decided. The tag list still reserves the names of pattern tests (2.6).
- The only mappings are the two in ADR-025 2.4. Other constructs that `fix` can correct (`::`, `=>` and `~>` arrows, integers among decimals) are refused by `normalize`; adding them is a later amendment.
- The packages have no `format` option on `normalize` today and gain none here; the TypeScript package has no `fix` and gains none.
- The packages' `normalize` changes its settings, which is a breaking change to their API. Publishing releases is not part of this work.
- Comment preservation (2.8) is already built for the multiline form, the stream and composition; only the new `normalize` and the corrections remain.
- Text tags are not kept in the database (ADR-025 3.5).

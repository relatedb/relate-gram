# Feature Specification: The match command

**Feature Branch**: `021-match-command`

**Created**: 2027-01-01

**Status**: Implemented

**Input**: User description: "The match command, implementing accepted ADR-026 (design/adr/ADR-026-match-command.md), parent RFC-010. Rust crate only."

This specification implements ADR-026, which decides the command's form, what a pattern is, what it
means to match, what is written and how damaged input is treated. Section numbers below (for example
"ADR-026 2.3") refer to it; it wins where the two differ. The problem it answers is shown by
`demos/16-match-without-tools`.

Two terms are used throughout. A **pattern** is gram text naming one node, or one relationship with
its two ends. An **element** is one node or one relationship of the graph.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Find elements and get gram back (Priority: P1)

Someone keeping a graph in gram files asks for the nodes with a label or a property value, and gets
those nodes, whole, as gram, however the files are laid out.

**Why this priority**: it is the command's purpose, and the smallest part that is useful alone.

**Independent Test**: run node patterns over the graph of demo 16 in each written form and compare the results.

**Acceptance Scenarios**:

1. **Given** the demo 16 graph, **When** `(:Person)` is matched, **Then** `ada`, `grace` and `cy` are written and `adam` (label `PersonAlias`) is not.
2. **Given** the same graph as a hand-written file, as one element per line, with one property per line and as a layout directory, **When** `({city: "London"})` is matched in each, **Then** all four write the same output: `ada`, `cy` and `engine`.
3. **Given** a pattern nothing satisfies, **When** it is matched, **Then** nothing is written and the exit status is 1.
4. **Given** a match, **When** its output is matched again with the same pattern, **Then** the output is the same text.

---

### User Story 2 - Follow relationships (Priority: P1)

Someone asks a question that spans a relationship and both its ends, such as who in London works on
a project, and gets the relationships with their end nodes, so that the result is a graph on its own.

**Why this priority**: line tools cannot answer it at all.

**Independent Test**: run relationship patterns over demo 16 and check the output with `check --join`.

**Acceptance Scenarios**:

1. **Given** the demo 16 graph, **When** `(:Person {city: "London"})-[:WORKS_ON]->(:Project)` is matched, **Then** `ada`, `cy`, `engine` and the two `WORKS_ON` relationships are written, and the output passes `check --join`.
2. **Given** the same graph, **When** the arrow of a pattern is reversed, **Then** it matches nothing; **When** the arrow is undirected, **Then** it matches as both directions do together.
3. **Given** several patterns with `-e` or from a file with `-f`, **When** they overlap, **Then** each matched element is written once.
4. **Given** the pattern `(a)-->(a)`, **When** it is matched, **Then** only self-loops and their node are written.

---

### User Story 3 - Search a damaged graph (Priority: P2)

After a bad git merge, someone searches for an element that now has two definitions, or whose end
node is missing, and sees every definition, with the problems reported.

**Why this priority**: a main use of searching files rather than a database, and it depends on stories 1 and 2.

**Independent Test**: run `match` over fixtures holding duplicates, undefined references and a file that does not parse.

**Acceptance Scenarios**:

1. **Given** one identifier defined twice with different properties, **When** a pattern satisfied by only the second is matched, **Then** both definitions are written with their comments, the duplicate is reported and the exit status is 2.
2. **Given** a relationship to a node nothing defines, **When** it is matched, **Then** the node stays a bare reference in the output and the exit status is 2.
3. **Given** two inputs of which one has a syntax error, **When** a pattern is matched, **Then** matches from the other are written, the error is reported and the exit status is 2.

---

### User Story 4 - Ask where, how many and which files (Priority: P2)

Someone using `match` to go and edit, or in a script, asks for locations, a count, file names or
only the exit status.

**Why this priority**: it connects a match to the editor and to scripts; the gram output works without it.

**Independent Test**: run each option over the layout directory of demo 16.

**Acceptance Scenarios**:

1. **Given** a match in a directory, **When** `-n` is given, **Then** each matched definition gets a `file:line:column` line, followed by a tab and its identifier, that points at its first character in the source.
2. **Given** an element defined twice, **When** `-c` is given, **Then** it is counted once; **When** `-n` is given, **Then** it has two lines.
3. **Given** the same search, **When** `-l` is given, **Then** each file holding a matched definition is named once; **When** `-q` is given, **Then** nothing is written to standard output and the exit status is unchanged.

---

### User Story 5 - Look up by identifier and shorten the output (Priority: P3)

Someone who knows an identifier fetches that element, and someone preparing an edit asks for end
nodes as bare references.

**Why this priority**: both refine results that stories 1 and 2 already give.

**Independent Test**: run `--id` and `--empty-ends` over demo 16.

**Acceptance Scenarios**:

1. **Given** the demo 16 graph, **When** `--id ada` is matched, **Then** only `ada` is written (`(ada)` as a pattern matches every node).
2. **Given** a relationship identifier, **When** it is given to `--id`, **Then** the relationship and its two end nodes are written.
3. **Given** `(:Person)-[:WORKS_ON]->()` and `--empty-ends`, **When** it is matched, **Then** each node that is only an end is written as `(ada {})`, and a node also matched by a node pattern or `--id` is written whole.

---

### Edge Cases

- A longer path, a header record, an annotation, a bracket pattern, a two-headed arrow, a bare word (`null` included), or one name used for a node and a relationship in a pattern: a usage error with the position in the pattern, before any input is read.
- More than 1,000 patterns, or more than 64 KiB of pattern text: a usage error.
- `--extension`, `--node-id-property`, `--relationship-id-property`, two of `-n`, `-c`, `-l`, `-q`, or one of them with `--format` or `--empty-ends`: a usage error.
- One identifier naming a node in one file and a relationship in another is searched and reported; the same conflict inside one file leaves that file unsearched.
- A dropped definition with its end nodes written inline is matched and written like any other.
- An `--id` that no input holds adds nothing, and does not by itself make the run a failure.
- Anonymous elements are each their own element; a path through an anonymous node stays joined when both its relationships match.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The command MUST accept the two forms of ADR-026 2.1, with files, standard input and directories as inputs, and MUST use no database.
- **FR-002**: Patterns MUST be read as ADR-026 2.2 states, all of them before any input is searched, with usage errors that give the position.
- **FR-003**: Matching MUST follow ADR-026 2.3, including the comparison of values, and each matched element MUST appear once.
- **FR-004**: `--id` MUST select as ADR-026 2.3 states, in union with the patterns.
- **FR-005**: Gram output MUST follow ADR-026 2.4: one element per line by default, `--format multiline`, `-o FILE`, comments of matched elements kept, no header record, and nothing at all for no match.
- **FR-006**: `--empty-ends`, `-n`, `-c`, `-l` and `-q` MUST behave as ADR-026 2.4 states.
- **FR-007**: Input with problems MUST be searched or skipped as ADR-026 2.5 lists, with diagnostics on standard error.
- **FR-008**: Every definition of an element MUST be searched, including those the reader sets aside (ADR-026 2.6), with correct positions and comments.
- **FR-009**: The exit status MUST follow ADR-026 2.7.
- **FR-010**: A comparison test MUST show that `match` and the equivalent database query select the same elements over the test fixtures (ADR-026 2.3).
- **FR-011**: Demo 16 MUST gain its `match` half, and the user documentation MUST describe the command, its pattern rules and its exit statuses.

### Key Entities

- **Pattern**: one node, or one relationship with its ends, with optional names, labels, type, properties and direction.
- **Element**: a node or relationship of the graph formed by all inputs; identified elements are one element across files.
- **Definition**: one place in the source that gives an element its content. An element usually has one; damaged input can give it several, and an undefined node has none.
- **Result**: the set of matched elements, written as gram or reported as locations, a count, file names or a status.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Each question that demo 16 shows line tools failing on (an element by identifier, a label, a property in multiline files, relationships with their ends, a condition spanning both) is answered by one command with exactly the right elements.
- **SC-002**: The four written forms of one graph give identical gram output for the same patterns.
- **SC-003**: `match` and the database query agree on every case of the comparison test.
- **SC-004**: Every location reported by `-n` opens on the start of the definition, including definitions the reader sets aside.
- **SC-005**: Gram output from undamaged input passes `check --join` unchanged.
- **SC-006**: A search takes no more than twice as long as `check --join` of the same inputs, with up to 1,000 patterns given one at a time.

## Assumptions

Choices ADR-026 does not spell out:

- A node that nothing defines has no definition, so `-n` and `-l` report no location for it. `-c` counts it.
- The end nodes of a relationship selected by `--id` are "only ends", so `--empty-ends` empties them.
- `-n` and `-l` list in the order of the inputs, then of position.
- With no match, `-c` writes `0`, and `-n` and `-l` write nothing.
- `--format lines` is accepted and names the default.
- `-f -` reads patterns from standard input, which can then not also be an input.
- Pattern text holding no pattern (empty, or comments only), with no `--id`, is a usage error.

Scope:

- Rust command only; the Python and TypeScript packages do not offer `match`.
- Out of scope: the items ADR-026 section 4 leaves for later (pattern forms gram cannot spell, ranges and regular expressions, patterns in other commands, neighbours beyond a match's ends, an index).
- The exit status rule of ADR-009 2.3 is already in place.

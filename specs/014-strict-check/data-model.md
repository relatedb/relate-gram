# Data Model: Strict Check

- **Input**: a name (path or `<stdin>`) and its bytes.
- **SetOptions**: `require_ids: bool`.
- **SetReport**: `diagnostics: Vec<SetDiagnostic>`, ordered by input index and then span start; `has_errors()`.
- **SetDiagnostic**: `input: usize` (index into the inputs) and a `Diagnostic`.
- **Join tables** (internal): for each identifier text, its kind (node or relationship), its first appearance `(input, span)`, its definition `(input, span)` if any, and for relationships the endpoint identifiers and type of the definition.
- **New codes**: `id.undefined-reference` (error), `id.missing` (error). Existing codes keep their meaning.

Rules (from ADR-020 sections 2.2 and 2.3): kinds are fixed by first appearance in input order; one definition per identifier across inputs; relationship appearances name the same endpoints as the definition; a node referenced and defined in no input is undefined; a relationship referenced and defined in no input is `id.rel-never-defined`; with `require_ids`, every anonymous node and relationship (annotation relationships excepted) is `id.missing`.

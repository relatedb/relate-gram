# Research: The match command

ADR-026 decides the behaviour. This records what had to be found out to build it, and the choices it leaves open.

## R1. Dropped definitions (amends ADR-026 2.6)

Probed with `gram-frame` 0.1.11. `duplicate-definition` and `endpoint-conflict` carry `focus_span` (the identifier,
backticks included) and `span` (the dropped element). A relationship on a dropped element is removed with **no
diagnostic**: after `(a:P)`, the text `(c)-[s:U]->(a:X)-[t:U]->(d)` loses `s` and `t`.

- **Decision**: blank each `focus_span` (one space per byte) in a working copy, lower again, repeat until neither
  code remains; restore identifiers by the start of the node pattern or arrow. ADR-026 2.6 is amended.
- **Rejected**: re-read the reported span (misses the cascade).
- A blanked restatement, `(y)-[ ]->(x)`, is a relationship with no type and no content: the profile's
  `rel.no-type` for it is ignored, and it is a reference.

## R2. Splitting pattern text

Pattern statements are separate, but `gram-frame` resolves identifiers across a whole text, so `(a:P) (a:Q)`
would be a duplicate definition.

- **Decision**: split pattern text into statements with a small scanner that knows strings, fences, comments and
  brackets: a statement starts with `(` and continues while the next text after a `)` at depth 0 starts an arrow.
  Each statement is lowered and profiled on its own. Anything else at the start of a statement is an error.
- **Rejected**: `tree-sitter-gram` for splitting (ADR-016, ADR-007: a dev-dependency only).

## R3. Reading pattern values

- **Decision**: the Relate profile runs on each statement in a pattern mode that allows the undirected arrow and a
  relationship with no type. Values, tags and positions are then exactly those of the data profile.
- A second definition inside one statement, `(a:P)-->(a:Q)`, is a usage error, as in data.

## R4. Reading the inputs once

- **Decision**: `match` calls the strict check (`check_set_with`) and takes each input's lowering from its callback.
  The per-file profile run decides whether a file is searched, so a `kind-conflict` inside a file (not searched)
  is told apart from one across files (searched).
- A directory gives its `*.gram` files without a layout's `root.gram`; the layout rules are not applied.

## R5. Choices ADR-026 leaves open

| Question | Choice |
|---|---|
| A relationship that nothing defines | Like an undefined node: matches a pattern with no type and no property; written as a reference |
| Location of a relationship in `-n` | The start of its arrow, as `check` reports it |
| Standard input in `-n` and `-l` | `-` |
| `-o FILE` with no match | An empty file, as a shell redirect would leave |
| Warnings | Shown unless `-q`, except those only a load has (`value.tag-dropped`, `file.record-not-stored`) |
| Comments of a node emptied by `--empty-ends` | The element's comments stay; property comments go with the properties |

## R6. Equality of typed values

The profile already holds each typed value as a tag and normal content (`typed` module). **Decision**: equal when
both are equal. The comparison test with Relate (ADR-026 2.3) is the judge; where it differs, the comparison changes.

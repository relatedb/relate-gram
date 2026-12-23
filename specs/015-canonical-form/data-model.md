# Data model

- **Element**: `kind` (node or relationship), `id` (optional), `labels` (a node's, sorted on writing) or `rel_type`, `ends` (a relationship's start and end: an identifier or an inline anonymous node), `props` (key, written value text, `is_embedding`), `defined` (definition or reference).
- **Unit**: one or more elements written together: an element, or a chain of hops through anonymous nodes.
- **Document**: an optional record (kind first, other keys sorted) and the units.
- **Drift**: `(line number, found line, expected line)`.

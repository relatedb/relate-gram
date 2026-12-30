# Data model

- **Source**: the files of one input, each `name` and `bytes`; optional root header of a layout directory.
- **Parsed input**: one `Document` (elements in canonical units, each with its file and position) and an optional header (ordered key and value pairs).
- **Element table** (`merge`): identifier to node (labels, properties, defined) or relationship (type, properties, start, end). Anonymous elements pass through.
- **Renaming** (`sum`): per input, old identifier to new.
- **Result**: text (`sum`, `merge`) or root and partition files (`part`), warnings, and a summary (identifiers renamed; property values and types replaced).

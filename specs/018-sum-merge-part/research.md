# Research and decisions

- **Model.** Combine `canonical::Document`s, one per file. Rejected: combining load plans, which hold Relate values and lose the written spelling the multiline writer keeps.
- **Gate.** `strict::check_set_with` per input, so a directory is held to the same rules as under `check --join`.
- **Header values.** Accumulated as `gram_value::Value`s taken from the parse, so types are compared as values, not as text.
- **Where the header rule lives.** In the strict check, which every "read as one graph" path already calls.
- **Layout roots under `check --join`.** Inside one layout directory any record outside `root.gram` is a second record (ADR-020 section 8). Across inputs a root counts only when it has keys beyond `kind`, `files` and `partition`, as ADR-024 section 2.4 says it contributes a header only then; two plain layouts can therefore still be checked together.
- **Relationship placement in `part`.** By the start node's identifier (ADR-024 section 2.4), not by the relationship's own, which `export --dir` can use only because it requires the storage shape.
- **A later record and `load`.** The record's text is cut from its file and put first; element order is unchanged.
- **Exit status.** 1 for errors in the inputs, 2 for usage (ADR-009). `identify` keeps its own statuses.

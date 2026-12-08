# relate-gram for Python

Load [gram](https://github.com/gram-data/tree-sitter-gram) files into a [Relate](https://relatedb.ai/) database you already hold, and write a database back out as gram. It is the Python counterpart of the Rust crate `relate-gram`, with the same rules (a strict subset of gram that maps directly to Cypher) and the same located errors.

```python
import relate
from relate_gram import load, export, check, LoadSettings

conn = relate.connect(":memory:")                  # or a connection to a database on disk
report = load(conn, '(a:Person {name: "Ada"})-[:KNOWS]->(b:Person {name: "Bo"})')
print(report.counts.nodes_created)                 # 2
print(export(conn))                                # the database as gram
print([d.code for d in check("(a)-->(b)").diagnostics if d.is_error()])   # ['rel.no-type']
```

- `check(text, settings=None)` reads and plans text without a database and returns the diagnostics (code, severity, message, line, column, byte offset).
- `load(connection, text, settings=None)` loads in one transaction; a failed load changes nothing and raises `LoadFailure` (with `.diagnostics` and `.total`). It is refused inside an open transaction.
- `export(connection, settings=None)` returns gram text, or raises `ExportFailure`.
- `normalize(text)` returns the text a load and an export of it would give.

What is accepted and rejected is in the repository's `docs/supported-gram.md`; the decision for this package is ADR-017.

Requires Python 3.10 or later and installs wheels only: `gram-frame` (reads gram), `gram-value` and `relate-db`.

## Conformance

The package runs the language-neutral collection in `conformance/` (ADR-015), in both passes of the 16-bit flag. Collection version: see `conformance/VERSION`. Run it with:

```bash
pip install ./python pytest
pytest python/tests
CONFORMANCE_REPORT_ONLY=1 pytest python/tests/test_conformance.py   # a summary, and python/conformance-results.gram
```

Result today: every `check`, `load`, `export` and `reject` case passes or is skipped by name; the `fix` cases are not applicable because the package does not offer `fix`. The one known failure, with its reason, is in `python/tests/known-failures.gram`: `load/typed-date`, because `relate-db`'s Python driver cannot return a date before year 1.

## Limits until gram-frame returns provenance

The `gram-frame` Python binding returns rows and diagnostics but not provenance (gram-data/gram-frame#21). It does not show an arrow's form, `::`, or an octal literal, so `src/relate_gram/scan.py` reads those from the text (switch: `profile.USE_SOURCE_SCAN`, ADR-017 section 2.7). When the binding carries provenance the scan is deleted and `fix` follows.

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
- `fix(text, options=None)` repairs what the strict loader rejects (ADR-010) and returns the new bytes, the fixes applied and the problems that remain; `FixOptions` carries the decisions only the author can make (a relationship type, a direction, how to read an octal) and `annotate` to mark the lines that still have an error.
- `sum(inputs)`, `merge(inputs)` and `part(input, files=4096)` combine and divide graphs as text, with no database (ADR-024): `sum` keeps every element and renames colliding identifiers, `merge` makes elements with one identifier one element, and `part` gives the files of a layout directory. They return a `ComposeResult` (`diagnostics`, `text` or `layout`, `has_errors()`).

The composition functions work on text and read and write no files. An input is a `str` or `bytes`, or for a directory `Source(files=[InputFile(name, data), ...], root=InputFile("root.gram", ...))`:

```python
from relate_gram import merge, part

print(merge(['(ada:Person {name: "Ada"})', '(ada:Author)']).text)
layout = part("(a)-[`a~1`:T]->(b)\n(a:A)\n(b:B)", files=4).layout   # layout.root, layout.files
```

`from relate_gram import sum` hides Python's built-in `sum`; `import relate_gram` and `relate_gram.sum` keep both.

What is accepted and rejected is in the repository's `docs/supported-gram.md`; the decision for this package is ADR-017.

## Strings and tags (ADR-025)

A string value is written in double or single quotes, or as a tagged string: one of the value tags (`date`, `time`, `localtime`, `datetime`, `localdatetime`, `duration`, `point`, `uuid`, `embedding`) or a text tag (`md`, `html`, `css`, `svg`, `json`, `yaml`, `sql`, `cypher`, `gram`). A bare word is `value.string-unquoted`, a backticked or fenced string without a tag is `value.string-backticked`, and any other tag is `value.tag-unknown`. A database does not keep a text tag: `load` warns with `value.tag-dropped`.

To convert from an earlier release:

- Convert existing files once with the Rust command, `relate-gram normalize FILE -o FILE`, or quote their strings with `fix`. An unknown tag has to be changed by hand.
- Remove the `tags` setting and `TagPolicy`; they are gone.
- `normalize` is removed from the package. It is a command of the Rust crate. For the text a database would export, `load` into `relate.connect(":memory:")` and `export`.
- A layout directory written earlier has a bare `kind` and `partition` in `root.gram`. Run `fix` on that file and write the result back.

Requires Python 3.10 or later and installs wheels only: `gram-frame` 0.1.11 (reads gram, with provenance), `gram-value` and `relate-db`.

## Conformance

The package runs the language-neutral collection in `conformance/` (ADR-015), in both passes of the 16-bit flag. Collection version: see `conformance/VERSION`. Run it with:

```bash
pip install ./python pytest
pytest python/tests
CONFORMANCE_REPORT_ONLY=1 pytest python/tests/test_conformance.py   # a summary, and python/conformance-results.gram
```

Result today: every `check`, `load`, `export`, `reject` and `fix` case passes or is skipped by name. There are no known failures (`python/tests/known-failures.gram`). Cases that need something the installed Relate lacks (16-bit vectors, which `relate-db` 1.6 dropped, or a date before year 1, which the driver of 1.5 cannot return) are not applicable; the probes of the collection decide.

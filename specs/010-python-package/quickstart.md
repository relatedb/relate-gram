# Quickstart: the Python package

```bash
python -m venv .venv && . .venv/bin/activate
pip install ./python pytest
pytest python/tests
```

```python
import relate
from relate_gram import load, export, check, LoadSettings

conn = relate.connect(":memory:")
report = load(conn, "(a:Person {name: \"Ada\"})-[:KNOWS]->(b:Person {name: \"Bo\"})", LoadSettings())
print(report.counts.nodes_created)    # 2
print(export(conn))                   # the database as gram
print([d.code for d in check("(a)-->(b)").diagnostics if d.is_error()])  # ['rel.no-type']
```

Expected: the load creates two nodes and one relationship in one transaction; `check` reports `rel.no-type`.

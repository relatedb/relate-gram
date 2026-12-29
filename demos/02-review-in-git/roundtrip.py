"""Edit a graph with Cypher, then review the change as a text diff.

The database is the working copy; gram is the form you commit and review. A load makes the database
from team.gram; export writes it back out in a stable order, so a change to the data is a small diff
of the file and nothing else.

Run: python roundtrip.py
"""
import difflib
from pathlib import Path

import relate
from relate_gram import export, load, normalize

source = Path(__file__).with_name("team.gram").read_bytes()

conn = relate.connect(":memory:")
load(conn, source)
before = export(conn)

# Work in the database as you would in any application: ordinary Cypher.
cur = conn.cursor()
cur.execute("MATCH (p:Project {name: 'Gram'}) SET p.status = 'shipped'")
cur.execute("MATCH (a:Person {name: 'Alan'}) SET a.role = 'design lead'")
cur.execute(
    "MATCH (g:Person {name: 'Grace'}), (p:Project {name: 'Gram'}) "
    "CREATE (g)-[:WORKS_ON {since: date('2026-01-12')}]->(p)"
)
conn.commit()
after = export(conn)

print("== The change, as a reviewer sees it in a pull request")
for line in difflib.unified_diff(
    before.splitlines(), after.splitlines(), "team.gram", "team.gram", lineterm="", n=0
):
    print(line)

# Loading a file you edited by hand is the same trip the other way. `normalize` writes the text a
# load and an export would give, so hand edits and exports can share one interchange form.
messy = b'(a:Person {role: "x", name:"Ada"})   (b:Person{name:"Bo"})\n(a)-[:KNOWS]->(b)\n'
print("\n== normalize: hand-written text in interchange form")
print(normalize(messy), end="")

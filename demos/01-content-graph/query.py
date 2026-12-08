"""Load site.gram into an in-memory Relate database and answer three questions about the site.

Run: python query.py
"""
from pathlib import Path

import relate
from relate_gram import load

QUERIES = [
    (
        "Posts tagged 'gram', oldest first",
        "MATCH (p:Post)-[:TAGGED]->(:Tag {slug: 'gram'}) "
        "RETURN p.title AS title, toString(p.published) AS published ORDER BY p.published",
    ),
    (
        "Related to 'hello-gram' (shared tags)",
        "MATCH (:Post {slug: 'hello-gram'})-[:TAGGED]->(t:Tag)<-[:TAGGED]-(b:Post) "
        "RETURN b.title AS title, count(t) AS shared ORDER BY shared DESC, title",
    ),
    (
        "Posts nothing links to",
        "MATCH (p:Post) WHERE NOT ()-[:LINKS_TO]->(p) RETURN p.title AS title ORDER BY title",
    ),
]

conn = relate.connect(":memory:")
report = load(conn, Path(__file__).with_name("site.gram").read_bytes())
print(f"loaded {report.counts.nodes_created} nodes and {report.counts.relationships_created} relationships")

for heading, cypher in QUERIES:
    cur = conn.cursor()
    cur.execute(cypher)
    print(f"\n== {heading}")
    for row in cur.fetchall():
        print(" | ".join(str(v) for v in row.values()))

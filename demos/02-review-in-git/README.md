# Edit with Cypher, review as text

A graph in a database is hard to review; a graph in a text file is a diff. This demo goes both ways.

1. `team.gram` is loaded into an in-memory database (identifiers keep elements recognizable).
2. Ordinary Cypher changes the data: a status, a role, and a new relationship.
3. `export` writes the database back as gram in a stable order, and the demo prints the difference from the
   original export. Three small changes are three small hunks, which is what a reviewer reads in a pull request.
4. `normalize` shows how hand-written text looks in interchange form, so files edited by hand and files written by
   `export` share one shape.

```bash
python roundtrip.py                   # needs: pip install ../../python
```

Elements loaded from the file keep their identifiers; an element created by Cypher has none, so export gives it a
generated one (`r3` above) until you name it in the file.

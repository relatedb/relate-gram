# A graph as source data

`site.gram` describes a small site: authors, tags, posts (with a typed `published` date) and the links between
posts. It is plain text that you can edit and review; the program turns it into a database and asks questions that
would take loops and joins over JSON.

- `query.py` (Python) and `node/query.mjs` (Node.js) load the file into an in-memory Relate database and run
  three Cypher queries: posts with a tag, posts related by shared tags, posts nothing links to.
- `expected.txt` is the output of both. They are the same program in two languages.

```bash
python query.py                       # needs: pip install ../../python
cd node && npm install && node query.mjs   # needs: the typescript package built, see ../README.md
```

An Astro or Next.js site does the same in a build step, an API route or a server component: hold a connection, load
the gram file with `@relate/contrib-gram`, and render pages from query results. The package runs in Node, not in
the browser or an edge runtime.

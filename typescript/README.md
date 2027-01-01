# @relate/contrib-gram for Node.js

Load [gram](https://github.com/gram-data/tree-sitter-gram) files into a [Relate](https://relatedb.ai/) database you already hold, and write a database back out as gram. It is the TypeScript counterpart of the Rust crate `relate-gram` and the Python package, with the same rules (a strict subset of gram that maps directly to Cypher) and the same located errors.

```ts
import { Database } from "@relate/relate";
import { init } from "@relate/contrib-gram";

const gram = await init();                          // loads the WebAssembly once
const conn = Database.open(":memory:").connect();   // or a database on disk
const report = gram.load(conn, '(a:Person {name: "Ada"})-[:KNOWS]->(b:Person {name: "Bo"})');
console.log(report.counts.nodesCreated);            // 2
console.log(gram.export(conn));                     // the database as gram
console.log(gram.check("(a)-->(b)").diagnostics.filter((d) => d.isError()).map((d) => d.code)); // ["rel.no-type"]
```

- `check(text, settings?)` reads and plans text without a database and returns the diagnostics (code, severity, message, line, column, byte offset).
- `load(connection, text, settings?)` is synchronous and loads in one transaction; a failed load changes nothing and throws `LoadFailure` (`.diagnostics`, `.total`). It is refused inside an open transaction (`load.in-transaction`).
- `export(connection, settings?)` returns gram text, or throws `ExportFailure`.
- `sum(inputs, settings?)`, `merge(inputs, settings?)` and `part(input, files = 4096, settings?)` combine and divide graphs as text, with no database (ADR-024): `sum` keeps every element and renames colliding identifiers, `merge` makes elements with one identifier one element, and `part` gives the files of a layout directory. They return a `ComposeResult` (`diagnostics`, `hasErrors`, `text` or `layout`).

The composition functions work on text and read and write no files. An input is a string or `Uint8Array`, or for a directory `{files: [{name, data}], root?: {name: "root.gram", data}}`:

```ts
console.log(gram.merge(['(ada:Person {name: "Ada"})', "(ada:Author)"]).text);
const layout = gram.part("(a)-[`a~1`:T]->(b)\n(a:A)\n(b:B)", 4).layout; // layout.root, layout.files
```

### Strings and tags

A string value is double or single quoted, or tagged: a value tag (`date`, `time`, `localtime`, `datetime`, `localdatetime`, `duration`, `point`, `uuid`, `embedding`) or a text tag (`md`, `html`, `css`, `svg`, `json`, `yaml`, `sql`, `cypher`, `gram`). A bare word, an untagged backticked string and any other tag are errors. The database does not keep a text tag: `load` reports `value.tag-dropped`, and `export` writes a quoted string.

### Converting existing files and scripts

- Convert existing files once with the Rust command, `relate-gram normalize FILE -o FILE`. An unknown tag needs a person.
- The `tags` setting and the `TagPolicy` type are gone: remove them.
- `normalize` is removed from the package, with no replacement function. It is a command of the Rust crate. For the text a database would export, `load` into `Database.open(":memory:")` and `export`.
- A layout directory written before has a bare `kind` and `partition` in `root.gram`: quote them (`kind: "composite-property-graph"`, `partition: "sha256"`).

What is accepted and rejected is in the repository's `docs/supported-gram.md`; the decision for this package is ADR-018.

A contributed package (`contrib`), outside the primary Relate distribution (`@relate/relate`, `@relate/relate-wasm`).

Requires Node 22.18 or later. `@relate/relate` is a peer dependency (install it in your project); it is a native module, so the package runs in Node (build, API route, server component) and not in a browser or an edge runtime. Run it in a worker if a load must not block.

## Conformance

The package runs the language-neutral collection in `conformance/` (ADR-015), in both passes of the 16-bit flag. Collection version: see `conformance/VERSION` (0.1.1 at this change). Run it with:

```bash
cd typescript
npm install
npm test
CONFORMANCE_REPORT_ONLY=1 node --test test/conformance.test.ts   # a summary, and typescript/conformance-results.gram
```

Result today: every `check`, `load`, `export` and `reject` case passes; `fix` is not offered, so its cases are not applicable. There are no known failures (`test/known-failures.gram`).

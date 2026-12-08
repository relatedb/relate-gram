# Quickstart: the TypeScript package

```bash
cd typescript
npm install
npm test
```

```ts
import { Database } from "@relate/relate";
import { init } from "@relate/contrib-gram";

const gram = await init();
const conn = Database.open(":memory:").connect();
const report = gram.load(conn, '(a:Person {name: "Ada"})-[:KNOWS]->(b:Person {name: "Bo"})');
console.log(report.counts.nodesCreated);      // 2
console.log(gram.export(conn));               // the database as gram
console.log(gram.check("(a)-->(b)").diagnostics.filter((d) => d.isError()).map((d) => d.code)); // ["rel.no-type"]
```

Expected: the load creates two nodes and one relationship in one transaction; `check` reports `rel.no-type`.

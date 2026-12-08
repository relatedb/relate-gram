// The same demo in Node: load site.gram into an in-memory Relate database and answer three questions.
//
// Run: npm install && node query.mjs   (from this directory)
import { readFileSync } from "node:fs";
import { Database } from "@relate/relate";
import { init } from "@relate/contrib-gram";

const QUERIES = [
  [
    "Posts tagged 'gram', oldest first",
    "MATCH (p:Post)-[:TAGGED]->(:Tag {slug: 'gram'}) " +
      "RETURN p.title AS title, toString(p.published) AS published ORDER BY p.published",
  ],
  [
    "Related to 'hello-gram' (shared tags)",
    "MATCH (:Post {slug: 'hello-gram'})-[:TAGGED]->(t:Tag)<-[:TAGGED]-(b:Post) " +
      "RETURN b.title AS title, count(t) AS shared ORDER BY shared DESC, title",
  ],
  [
    "Posts nothing links to",
    "MATCH (p:Post) WHERE NOT ()-[:LINKS_TO]->(p) RETURN p.title AS title ORDER BY title",
  ],
];

const gram = await init(); // loads the WebAssembly once
const conn = Database.open(":memory:").connect();
const report = gram.load(conn, readFileSync(new URL("../site.gram", import.meta.url)));
console.log(`loaded ${report.counts.nodesCreated} nodes and ${report.counts.relationshipsCreated} relationships`);

for (const [heading, cypher] of QUERIES) {
  console.log(`\n== ${heading}`);
  for (const row of conn.query(cypher).rows) {
    console.log(Object.values(row).map(String).join(" | "));
  }
}

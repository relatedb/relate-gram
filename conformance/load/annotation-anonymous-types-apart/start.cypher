CREATE (a:N {`@id`: 'a'}), (b:N {`@id`: 'b'});
MATCH (a {`@id`: 'a'}), (b {`@id`: 'b'}) CREATE (a)-[:R {`@id`: 'r'}]->(b);
MATCH (a {`@id`: 'a'}), (b {`@id`: 'b'}) CREATE (a)-[:`@Memo` {w: 1}]->(a), (a)-[:`@Memo` {w: 4, `@of`: 'r'}]->(b);

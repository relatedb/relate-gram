CREATE (a {`@id`: 'a'})-[:R {`@id`: 'r'}]->(b {`@id`: 'b'});
MATCH (a {`@id`: 'a'}), (b {`@id`: 'b'}) CREATE (a)-[:`@Doc` {`@of`: 'r', k: 1}]->(b);

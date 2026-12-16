CREATE (a {k: 1})-[:R {`@id`: 'r'}]->(b {k: 2});
MATCH (a {k: 1}), (b {k: 2}) CREATE (b)-[:`@Doc` {`@of`: 'r'}]->(a);

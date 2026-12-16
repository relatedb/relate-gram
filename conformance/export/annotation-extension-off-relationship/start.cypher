CREATE (a)-[:R {`@id`: 'r'}]->(b);
MATCH (a)-[:R]->(b) CREATE (a)-[:`@Doc` {`@of`: 'r'}]->(b);

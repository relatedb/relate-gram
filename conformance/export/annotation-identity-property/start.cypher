CREATE (a)-[:R {rid: 'r1'}]->(b);
MATCH (a)-[:R]->(b) CREATE (a)-[:`@Doc` {`@of`: 'r1', rid: 'd1'}]->(b);

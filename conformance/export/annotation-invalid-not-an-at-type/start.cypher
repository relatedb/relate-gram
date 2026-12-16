CREATE (a)-[:R {`@id`: 'r'}]->(b);
MATCH (a)-[:R]->(b) CREATE (a)-[:OTHER {`@of`: 'r'}]->(b);

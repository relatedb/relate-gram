CREATE (a:P {`@id`: 'a'});
MATCH (a) CREATE (a)-[:`@Doc` {`@id`: 'd', t: 'x'}]->(a), (a)-[:`@` {k: 1}]->(a);

CREATE (a:P {`@id`: 'a'});
MATCH (a {`@id`: 'a'}) CREATE (a)-[:`@Memo` {w: 1}]->(a);

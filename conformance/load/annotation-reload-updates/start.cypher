CREATE (a:P {`@id`: 'a'});
MATCH (a {`@id`: 'a'}) CREATE (a)-[:`@Memo` {`@id`: 'm', w: 1}]->(a);

CREATE (:Person:Admin {`@id`: "ada", name: "Ada", age: 36}), ({`@id`: "empty"}), (:Person {`@id`: "grace", name: "Grace"});
MATCH (a {`@id`: "ada"}), (g {`@id`: "grace"}) CREATE (a)-[:KNOWS {`@id`: "ada~k", since: 2001}]->(g);

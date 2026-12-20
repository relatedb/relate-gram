"""The merge scenarios of section 2.6 of the note (series A, B, C), written as graph operations.

Each scenario has a base (operations from an empty graph), operations on branch A and on branch B, and an
expectation:
  "clean"      the merge should succeed and give base + A + B
  "conflict"   the merge should stop with a conflict
  ("either", ops)   a conflict is acceptable, and so is a clean merge giving base + ops
  ("clean", ops)    the merge should succeed and give base + ops (when A then B is not the intent)
"""

import model

BASE = [
    ("node", "ada", ["Person"], {"name": "Ada", "role": "engineer"}),
    ("node", "bob", ["Person"], {"name": "Bob"}),
    ("node", "cy", ["Person"], {"name": "Cy"}),
    ("node", "gram", ["Project"], {"name": "Gram"}),
    ("node", "relate", ["Project"], {"name": "Relate"}),
    ("rel", "w1", "WORKS_ON", "ada", "relate", {"since": 2025}),
    ("rel", "w2", "WORKS_ON", "bob", "relate", {}),
]


def bulk(prefix, n):
    return [("node", f"{prefix}{k:03d}", ["Item"], {"name": f"{prefix.upper()}{k:03d}"}) for k in range(n)]


S = {}


def scenario(sid, title, a, b, expect="clean", base=BASE):
    S[sid] = {"id": sid, "title": title, "base": base, "a": a, "b": b, "expect": expect}


# A: independent changes, expected clean
scenario("A1", "set a property on two distant nodes",
         [("set", "ada", "role", "lead")], [("set", "relate", "status", "active")])
scenario("A2", "set different properties of one node",
         [("set", "ada", "role", "lead")], [("set", "ada", "city", "London")])
scenario("A3", "set a property and add a label on one node",
         [("set", "ada", "role", "lead")], [("label", "ada", "Admin")])
scenario("A4", "both create a node",
         [("node", "dee", ["Person"], {"name": "Dee"})], [("node", "eve", ["Person"], {"name": "Eve"})])
scenario("A5", "both add a relationship of one type from one node",
         [("rel", "k1", "KNOWS", "ada", "bob", {})], [("rel", "k2", "KNOWS", "ada", "cy", {})])
scenario("A6", "both add a parallel relationship between the same two nodes",
         [("rel", "k1", "KNOWS", "ada", "bob", {"since": 2024})],
         [("rel", "k2", "KNOWS", "ada", "bob", {"since": 2025})])
scenario("A7", "add a relationship to a node the other branch edits",
         [("rel", "w3", "WORKS_ON", "cy", "gram", {})], [("set", "gram", "status", "shipped")])
scenario("A8", "set a property on two adjacent nodes",
         [("set", "bob", "role", "designer")], [("set", "cy", "role", "writer")])
scenario("A9", "both create 100 nodes", bulk("a", 100), bulk("b", 100))
scenario("A10", "delete a node with its relationships; edit its neighbor",
         [("delnode", "bob")], [("set", "cy", "role", "writer")])
scenario("A11", "remove one property; set another on the same node",
         [("unset", "ada", "role")], [("set", "ada", "name", "Ada_L")])
scenario("A12", "make the same change on both branches",
         [("set", "ada", "role", "lead")], [("set", "ada", "role", "lead")])

# B: real conflicts, expected conflict
scenario("B1", "set one property to different values",
         [("set", "ada", "role", "lead")], [("set", "ada", "role", "manager")], "conflict")
scenario("B2", "delete a node; edit it",
         [("delnode", "cy")], [("set", "cy", "role", "writer")], "conflict")
scenario("B3", "delete a node; add a relationship to it",
         [("delnode", "gram")], [("rel", "w3", "WORKS_ON", "cy", "gram", {})], "conflict")
scenario("B4", "create one identifier with different content",
         [("node", "dee", ["Person"], {"name": "Dee"})],
         [("node", "dee", ["Person"], {"name": "Deirdre"})], "conflict")
scenario("B5", "change a relationship's type; set a property on it",
         [("retype", "w1", "LEADS")], [("set", "w1", "hours", 10)], "conflict")
scenario("B6", "move one relationship's end to different nodes",
         [("move", "w2", "gram")], [("move", "w2", "cy")], "conflict")

# C: identity events
scenario("C1", "both add an anonymous relationship",
         [("rel", "_a", "KNOWS", "ada", "bob", {})], [("rel", "_b", "KNOWS", "bob", "ada", {})])
scenario("C2", "rename a node; edit it",
         [("rename", "ada", "lovelace")], [("set", "ada", "role", "lead")],
         ("clean", [("rename", "ada", "lovelace"), ("set", "lovelace", "role", "lead")]))
scenario("C3", "rename a node; add a relationship to it by its old name",
         [("rename", "gram", "gramlang")], [("rel", "w3", "WORKS_ON", "cy", "gram", {})],
         ("either", [("rename", "gram", "gramlang"), ("rel", "w3", "WORKS_ON", "cy", "gramlang", {})]))
scenario("C4", "both create the same real-world person under different identifiers",
         [("node", "lovelace", ["Person"], {"name": "Lovelace"})],
         [("node", "ada_l", ["Person"], {"name": "Lovelace"})])
C5_BASE = BASE + [("node", "ada2", ["Person"], {"name": "Ada2"}),
                  ("rel", "w9", "WORKS_ON", "ada2", "gram", {})]
scenario("C5", "merge a duplicate into its original; edit the duplicate",
         [("rel", "w10", "WORKS_ON", "ada", "gram", {}), ("delnode", "ada2")],
         [("set", "ada2", "role", "lead")], "conflict", base=C5_BASE)
scenario("C6", "change the name (the markdown vault's key); edit another property",
         [("set", "ada", "name", "Lovelace")], [("set", "ada", "role", "lead")])


def expected(s):
    """The expected graph for a scenario, or None when a conflict is expected."""
    base = model.apply(model.empty(), s["base"])
    e = s["expect"]
    if e == "clean":
        return model.apply(model.apply(base, s["a"]), s["b"])
    if e == "conflict":
        return None
    return model.apply(base, e[1])

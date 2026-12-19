"""Generate SPIKE-017's datasets: N nodes and N relationships, written in
the canonical one-element-per-line form the spike codec writes back, in
three layouts: one file, partition files, one file per element.

usage: gen17.py OUT N [PARTS]
"""
import os
import random
import sys

out, n = sys.argv[1], int(sys.argv[2])
parts = int(sys.argv[3]) if len(sys.argv) > 3 else 64
rng = random.Random(17)
first = ["Ada", "Grace", "Lin", "Mary", "Alan", "Edsger", "Barbara", "Ken", "Frances", "John"]
city = ["Malmo", "Oslo", "Leeds", "Lyon", "Porto", "Turku", "Gent", "Graz"]


def node(i):
    k = f"p{i:06d}"
    return k, (f'({k}:Person {{age: {20 + i % 60}, city: "{rng.choice(city)}", '
               f'n: {i}, name: "{rng.choice(first)} {i}"}})')


def rel(j):
    a, b = rng.randrange(n), rng.randrange(n)
    k = f"k{j:06d}"
    return k, f"p{a:06d}", f"(p{a:06d})-[{k}:KNOWS {{since: {1990 + j % 35}}}]->(p{b:06d})"


nodes = [node(i) for i in range(n)]
rels = [rel(j) for j in range(n)]


def write(path, lines):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w") as f:
        f.write("".join(l + "\n" for l in lines))


# one file: nodes then relationships, each sorted by key
write(f"{out}/one/graph.gram", [l for _, l in nodes] + [l for _, _, l in rels])

# partitions: a node's partition is its number mod PARTS; a relationship
# lives with its start node
bucket = {}
for k, l in nodes:
    bucket.setdefault(int(k[1:]) % parts, ([], []))[0].append(l)
for k, s, l in rels:
    bucket.setdefault(int(s[1:]) % parts, ([], []))[1].append((k, l))
for p, (ns, rs) in bucket.items():
    write(f"{out}/parts/part-{p:03d}.gram", ns + [l for _, l in sorted(rs)])

# one file per element, in a fan-out of 256 directories
for k, l in nodes:
    write(f"{out}/elements/n/{k[-2:]}/{k}.gram", [l])
for k, s, l in rels:
    write(f"{out}/elements/r/{k[-2:]}/{k}.gram", [l])

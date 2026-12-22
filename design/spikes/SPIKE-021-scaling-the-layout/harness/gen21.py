"""Generate SPIKE-021's graphs in the ADR-022 layout: N elements (N/2 nodes,
N/2 relationships, one per node), partitioned by the top k bits of the first
two bytes of SHA-256 of the partition key (a node's identifier; a
relationship's text before its first `~`), one file per non-empty partition,
elements in byte order of the identifier. Relationship ids are ADR-023's
`source~suffix`, backtick-quoted.

usage: gen21.py OUT N FILES [FILES...]   (writes OUT/f<FILES>/p<hex>.gram for each)
"""
import hashlib
import math
import os
import random
import sys

out, n = sys.argv[1], int(sys.argv[2])
counts = [int(a) for a in sys.argv[3:]]
half = n // 2
rng = random.Random(21)
first = ["Ada", "Grace", "Lin", "Mary", "Alan", "Edsger", "Barbara", "Ken", "Frances", "John"]
city = ["Malmo", "Oslo", "Leeds", "Lyon", "Porto", "Turku", "Gent", "Graz"]

keys = [f"p{i:08d}" for i in range(half)]
digest16 = [int.from_bytes(hashlib.sha256(k.encode()).digest()[:2], "big") for k in keys]

# (sort key, line, node index) per element
items = []
for i, k in enumerate(keys):
    items.append((k, f'({k}:Person {{age: {20 + i % 60}, city: "{rng.choice(city)}", '
                     f'n: {i}, name: "{rng.choice(first)} {i}"}})', i))
for i, k in enumerate(keys):
    rid = f"{k}~0"
    items.append((rid, f"({k})-[`{rid}`:KNOWS {{since: {1990 + i % 35}}}]->({keys[rng.randrange(half)]})", i))
items.sort(key=lambda t: t[0].encode())

for files in counts:
    k = int(math.log2(files))
    assert 1 << k == files and 0 <= k <= 16
    width = max(1, (k + 3) // 4)
    d = f"{out}/f{files}"
    os.makedirs(d, exist_ok=True)
    buckets = {}
    shift = 16 - k
    for key, line, i in items:
        b = (digest16[i] >> shift) if k else 0
        buckets.setdefault(b, []).append(line)
    sizes = []
    for b, lines in buckets.items():
        text = "".join(l + "\n" for l in lines)
        with open(f"{d}/p{b:0{width}x}.gram", "w") as f:
            f.write(text)
        sizes.append(len(text))
    sizes.sort()
    print(f"f{files}: {len(buckets)} files, mean {sum(sizes)//len(sizes)} B, "
          f"max {sizes[-1]} B, total {sum(sizes)} B", flush=True)

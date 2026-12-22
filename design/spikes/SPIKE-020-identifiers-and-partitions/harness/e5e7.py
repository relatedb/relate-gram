"""E5: root writer-prefix collisions. E7: re-import identifier stability."""
import hashlib, math, random
out = []
out.append("## E5: probability that two of W root writers draw the same random suffix (birthday bound 1 - exp(-W(W-1)/2^(b+1)))\n")
out.append("| Writers | 24 bits | 32 bits | 40 bits | 48 bits |\n| --- | --- | --- | --- | --- |")
for W in (32, 1000, 10_000, 1_000_000):
    row = [f"{-math.expm1(-W*(W-1)/2/2**b):.2e}" for b in (24, 32, 40, 48)]
    out.append(f"| {W:,} | " + " | ".join(row) + " |")
# Monte Carlo check at 24 bits, 1000 writers
r = random.Random(1); trials = 2000
hit = sum(1 for _ in range(trials) if len({r.getrandbits(24) for _ in range(1000)}) < 1000)
out.append(f"\nMonte Carlo, 1,000 writers, 24 bits: {hit}/{trials} trials collide ({hit/trials:.3f}); bound {-math.expm1(-1000*999/2/2**24):.3f}.")
# counter restart: a writer that loses its counter state and restarts at 0 reissues ids
out.append("\nCounter state: a writer `p7` that restarts its per-writer counter reissues `p7_0..` — every minted id already pushed is a duplicate definition. "
           "A delegated child prefix (`p7_3`) restarted the same way reissues the whole subtree. Random suffixes have no such state to lose.")
# E7
N, CH, RM, AD = 10_000, 0.05, 0.02, 0.03
rows = [(f"user{i:05d}@x.org", f"Name {i}", f"city{i%97}") for i in range(N)]
r = random.Random(2)
order = list(range(N)); r.shuffle(order)
changed = set(order[:int(N*CH)]); removed = set(order[int(N*CH):int(N*(CH+RM))])
# new export: unchanged rows keep key and content; changed rows change a column; removed rows are gone; added rows land at random positions
new = []
for i, row in enumerate(rows):
    if i in removed: continue
    new.append((f"user{i:05d}@x.org", f"Name {i}", f"city{i%97}" + ("!" if i in changed else "")))
for k in range(int(N*AD)):
    pos = r.randrange(len(new)+1)
    new.insert(pos, (f"new{k:05d}@x.org", f"New {k}", "cityN"))
def hid(s): return "i" + hashlib.sha1(s.encode()).hexdigest()[:10]
schemes = {
    "row number": lambda row, idx: f"r{idx}",
    "hash of the row's content": lambda row, idx: hid("|".join(row)),
    "namespaced source key (crm:key)": lambda row, idx: "crm:" + row[0],
    "hash of namespace and key": lambda row, idx: hid("crm\0" + row[0]),
}
out.append("\n## E7: ids that keep naming the same record after a re-import (10,000 rows; 5% changed, 2% removed, 3% added at random positions)\n")
out.append("| Scheme | Unchanged records keeping their id | Changed records keeping their id | Ids reused for a different record |\n| --- | --- | --- | --- |")
for name, f in schemes.items():
    old = {f(row, i): row[0] for i, row in enumerate(rows)}
    newm = {f(row, i): row[0] for i, row in enumerate(new)}
    keys_old = {v: k for k, v in old.items()}
    keys_new = {v: k for k, v in newm.items()}
    unchanged = [i for i in range(N) if i not in changed and i not in removed]
    keep_u = sum(1 for i in unchanged if keys_old[rows[i][0]] == keys_new.get(rows[i][0]))
    keep_c = sum(1 for i in changed if keys_old[rows[i][0]] == keys_new.get(rows[i][0]))
    reused = sum(1 for k, v in newm.items() if k in old and old[k] != v)
    out.append(f"| {name} | {keep_u/len(unchanged):.1%} | {keep_c/len(changed):.1%} | {reused} |")
text = "\n".join(out)
open("../results/e5e7.md", "w").write(text + "\n"); print(text)

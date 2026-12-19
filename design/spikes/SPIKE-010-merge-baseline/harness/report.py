"""Turn results.json and edits.json into the tables in SPIKE.md."""
import json, sys, collections, os
root = sys.argv[1]
res = json.load(open(os.path.join(root, "results.json")))
adapters = list(dict.fromkeys(r["adapter"] for r in res))
scen = list(dict.fromkeys(r["scenario"] for r in res))
short = {"clean and correct": "ok", "false conflict": "FC", "expected conflict": "c",
         "clean, missed conflict": "MISS", "clean and wrong": "WRONG", "clean, does not load": "BAD",
         "HARNESS ERROR": "ERR"}
cell = {(r["adapter"], r["scenario"]): short[r["outcome"]] for r in res}
print("| Scenario | " + " | ".join(adapters) + " |")
print("| --- |" + " --- |" * len(adapters))
for s in scen:
    print(f"| {s} | " + " | ".join(cell[(a, s)] for a in adapters) + " |")
print()
print("| Format | ok | FC | c | MISS | WRONG | BAD |")
print("| --- | --- | --- | --- | --- | --- | --- |")
for a in adapters:
    c = collections.Counter(cell[(a, s)] for s in scen)
    print(f"| {a} | " + " | ".join(str(c[k]) for k in ["ok", "FC", "c", "MISS", "WRONG", "BAD"]) + " |")
print()
for r in res:
    if r.get("detail"):
        print(f"- {r['adapter']} {r['scenario']} {r['outcome']}: {r['detail']}")
print()
for r in res:
    if not r.get("merged", True):
        print(f"  {r['adapter']:28} {r['scenario']:4} files={len(r['files'])} hunks={r['hunks']} lines={r['lines']} {r['files']}")

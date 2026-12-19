"""Turn SPIKE-011's results.json, edits.json and tools.json into the tables in SPIKE.md."""
import collections, json, os, sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "SPIKE-010-merge-baseline", "harness"))
import scenarios  # noqa: E402

root = sys.argv[1]
res = json.load(open(os.path.join(root, "results.json")))
edits = json.load(open(os.path.join(root, "edits.json")))
tools = json.load(open(os.path.join(root, "tools.json")))
short = {"clean and correct": "ok", "false conflict": "FC", "expected conflict": "c",
         "clean, missed conflict": "MISS", "clean and wrong": "WRONG", "clean, does not load": "BAD",
         "HARNESS ERROR": "ERR"}
by = collections.OrderedDict()
for r in res:
    by.setdefault(r["adapter"], {})[r["scenario"]] = short[r["outcome"]]
expect_clean = [k for k, s in scenarios.S.items() if (s["expect"] if isinstance(s["expect"], str) else s["expect"][0]) == "clean"]
print("| Layout | clean of 16 | false conflicts | B: caught of 6 | B: missed | C3 |")
print("| --- | --- | --- | --- | --- | --- |")
for a, d in by.items():
    ok = sum(d[s] == "ok" for s in expect_clean)
    fc = ", ".join(s for s in expect_clean if d[s] == "FC")
    bs = [s for s in d if s[0] == "B"]
    print(f"| {a} | {ok} | {fc} | {sum(d[s] == 'c' for s in bs)} | "
          f"{', '.join(s for s in bs if d[s] == 'MISS') or '-'} | {d['C3']} |")
print()
print("| Layout | lines | grep id → whole element (of 10) | head -n K parses (of 30) | split -l 5 pieces parse | cat of two halves | lines added: node / rel |")
print("| --- | --- | --- | --- | --- | --- | --- |")
for a, t in tools.items():
    sp = next(k for k in t if k.startswith("split"))
    n = sp.split("(of ")[1].rstrip(")")
    e = edits[a]
    print(f"| {a} | {t['lines']} in {t['files']} file(s) | {t['grep whole element (of 10)']} | "
          f"{t['head -n K parses (of 30)']} | {t[sp]} of {n} | {'yes' if t['cat of two halves'] else 'no'} | "
          f"{e['E4 create one node']['added']} / {e['E4b create one relationship']['added']} |")

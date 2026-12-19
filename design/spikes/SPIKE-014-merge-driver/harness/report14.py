"""Turn SPIKE-014's results.json into the tables in SPIKE.md."""
import json, os, sys

d = json.load(open(os.path.join(sys.argv[1], "results.json")))
ab = {"clean and correct": "ok", "git conflict": "git", "check fails": "chk", "clean and wrong": "WRONG",
      "clean, deduplicated": "dedup", "HARNESS ERROR": "ERR"}
res = d["results"]
cfgs = list(dict.fromkeys(r["config"] for r in res))
scen = list(dict.fromkeys(r["scenario"] for r in res))
g = {(r["config"], r["scenario"]): r for r in res}
print("| Configuration | Clean and correct (of 16) | Real conflicts caught (of 8) | Silent damage | Conflict lines, B1–B6 and C5 |")
print("| --- | --- | --- | --- | --- |")
for c in cfgs:
    ok = sum(g[(c, s)]["outcome"] == "clean and correct" for s in scen if g[(c, s)]["expect"] == "clean")
    caught = sum(g[(c, s)]["outcome"] in ("git conflict", "check fails") for s in scen if g[(c, s)]["expect"] == "conflict")
    silent = [s for s in scen if g[(c, s)]["outcome"] == "clean and wrong"]
    lines = sum(g[(c, s)].get("lines", 0) for s in scen if s[0] == "B" or s == "C5")
    print(f"| {c} | {ok} | {caught} | {', '.join(silent) or '–'} | {lines} |")
print()
print("| Configuration | " + " | ".join(scen) + " |")
print("| --- |" + " --- |" * len(scen))
for c in cfgs:
    print(f"| {c} | " + " | ".join(ab[g[(c, s)]["outcome"]] for s in scen) + " |")
print()
ir = d["iresults"]
g2 = {(r["scheme"], r["setup"], r["scenario"]): r for r in ir}
schemes = list(dict.fromkeys(r["scheme"] for r in ir))
setups = list(dict.fromkeys(r["setup"] for r in ir))
iscen = list(dict.fromkeys(r["scenario"] for r in ir))
print("| Scheme | " + " | ".join(f"{s} (of 9)" for s in setups) + " |")
print("| --- |" + " --- |" * len(setups))
for sc in schemes:
    print(f"| {sc} | " + " | ".join(str(sum(ab[g2[(sc, st, x)]["outcome"]] in ("ok", "dedup") for x in iscen)) for st in setups) + " |")
print()
for sc in schemes:
    for st in setups:
        print(f"| {sc} | {st} | " + " | ".join(ab[g2[(sc, st, x)]["outcome"]] for x in iscen) + " |")

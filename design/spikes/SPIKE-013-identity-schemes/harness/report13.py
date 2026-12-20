"""Turn SPIKE-013's results.json into the tables in SPIKE.md."""
import collections, json, os, sys

d = json.load(open(os.path.join(sys.argv[1], "results.json")))
ab = {"clean and correct": "ok", "clean, deduplicated": "dedup", "git conflict": "git",
      "check fails": "chk", "clean and wrong": "WRONG", "HARNESS ERROR": "ERR"}
g = {(r["scheme"], r["setup"], r["scenario"]): r for r in d["results"]}
schemes = list(dict.fromkeys(r["scheme"] for r in d["results"]))
scen = list(dict.fromkeys(r["scenario"] for r in d["results"]))
setups = list(dict.fromkeys(r["setup"] for r in d["results"]))
print("| Scheme | Identifiers for ada, relate, w1, and a sub-agent's first node | " + " | ".join(f"{s} (of {len(scen)})" for s in setups) + " | Silent damage |")
print("| --- | --- |" + " --- |" * len(setups) + " --- |")
for sc in schemes:
    cells = []
    silent = []
    for st in setups:
        if (sc, st, scen[0]) not in g:
            cells.append("–")
            continue
        cells.append(str(sum(ab[g[(sc, st, x)]["outcome"]] in ("ok", "dedup") for x in scen)))
        silent += [f"{x} ({st})" for x in scen if ab[g[(sc, st, x)]["outcome"]] == "WRONG"]
    print(f"| {sc} | `{'`, `'.join(d['ids'][sc])}` | " + " | ".join(cells) + f" | {', '.join(silent) or '–'} |")
print()
for st in setups:
    print(f"**{st}**\n")
    print("| Scheme | " + " | ".join(scen) + " |")
    print("| --- |" + " --- |" * len(scen))
    for sc in schemes:
        if (sc, st, scen[0]) in g:
            print(f"| {sc} | " + " | ".join(ab[g[(sc, st, x)]["outcome"]] for x in scen) + " |")
    print()
for r in d["results"]:
    if r["outcome"] in ("clean and wrong", "check fails") and r.get("detail"):
        print(f"- {r['scheme']} {r['setup']} {r['scenario']} {r['outcome']}: {r['detail'][:160]}")

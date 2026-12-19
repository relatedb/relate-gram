"""Turn SPIKE-012's results.json into the tables in SPIKE.md."""
import collections, json, os, sys

res = json.load(open(os.path.join(sys.argv[1], "results.json")))
MODES = ["lenient", "strict", "combine"]
configs = list(dict.fromkeys(r["config"] for r in res))
by = collections.defaultdict(dict)
for r in res:
    by[r["config"]][r["scenario"]] = r

def summary(cfg, mode):
    c = collections.Counter()
    silent = []
    for sid, r in by[cfg].items():
        o, e = r["outcomes"][mode], r["expect"]
        if e == "clean":
            c[{"clean and correct": "ok", "git conflict": "git", "check fails": "check", "clean and wrong": "wrong"}[o]] += 1
            if o == "clean and wrong":
                silent.append(sid)
        elif e == "conflict":
            if o in ("git conflict", "check fails"):
                c["caught"] += 1
            else:
                silent.append(sid)
        else:  # C3: either a conflict or the relationship moved to the new name
            if o == "clean and wrong":
                silent.append(sid)
    return c, silent

print("| Configuration | Read | Clean and correct (of 16) | git conflict | Check fails | Real conflicts caught (of 7) | Silent damage |")
print("| --- | --- | --- | --- | --- | --- | --- |")
for cfg in configs:
    for mode in MODES:
        c, silent = summary(cfg, mode)
        print(f"| {cfg} | {mode} | {c['ok']} | {c['git']} | {c['check']} | {c['caught']} | {', '.join(silent) or '–'} |")
print()
for cfg in configs:
    for mode in MODES:
        for sid, r in by[cfg].items():
            if r["outcomes"][mode] in ("clean and wrong", "check fails") and r["details"].get(mode):
                print(f"- {cfg} {mode} {sid} {r['outcomes'][mode]}: {r['details'][mode][:160]}")

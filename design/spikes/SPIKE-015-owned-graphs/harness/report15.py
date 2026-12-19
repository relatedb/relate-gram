"""Summarize SPIKE-015's results.json as markdown tables. Usage: python3 report15.py RESULTS_DIR"""

import json
import os
import sys

CLEAN = ["A1", "A2", "A3", "A4", "A5", "A6", "A7", "A8", "A9", "A10", "A11", "A12", "C1", "C2", "C4", "C6"]
CONFLICT = ["B1", "B2", "B3", "B5", "B6", "C5"]  # B4 cannot occur: identifiers carry their graph
CAUGHT = {"reported to owner", "check fails", "ownership check fails", "git conflict"}


def transient(r):
    t = len(r.get("transient", []))
    return t - 1 if r.get("final_check") else t  # failing states before the final one


def main():
    rs = json.load(open(os.path.join(sys.argv[1], "results.json")))
    by = {}
    for r in rs:
        by.setdefault(r["config"], {})[r["scenario"]] = r
    print("## Series A to C\n")
    print("| Configuration | Clean and correct (of 16) | Caught (of 6) | Silent damage | False conflicts "
          "| Proposals | Owner commits | Rounds | States failing the check on the way |")
    print("| --- | --- | --- | --- | --- | --- | --- | --- | --- |")
    for cfg, d in by.items():
        if "absent" in cfg:
            continue
        ok = [s for s in CLEAN if d[s]["outcome"] == "clean and correct"]
        false = [s for s in CLEAN if d[s]["outcome"] != "clean and correct"]
        caught = [s for s in CONFLICT if d[s]["outcome"] in CAUGHT]
        silent = [s for s in CONFLICT if d[s]["outcome"] not in CAUGHT]
        ac = [d[s] for s in CLEAN + CONFLICT + ["B4", "C3"]]
        print(f"| {cfg} | {len(ok)} | {len(caught)} | {', '.join(silent) or '–'} | {', '.join(false) or '–'} "
              f"| {sum(r['proposals'] for r in ac)} | {sum(r['owner_commits'] for r in ac)} "
              f"| {max(r['rounds'] for r in ac)} | {sum(transient(r) for r in ac)} "
              f"({', '.join(r['scenario'] for r in ac if transient(r)) or '–'}) |")
    print("\n## Every run\n")
    print("| Configuration | Scenario | Outcome | Proposals | Owner commits | Rounds | Failing states on the way | Detail |")
    print("| --- | --- | --- | --- | --- | --- | --- | --- |")
    for r in rs:
        det = "; ".join(r.get("conflicts", [])) or r.get("detail", "") or ""
        if r.get("violations"):
            det = "; ".join(r["violations"])
        if r.get("pending"):
            det = "pending: " + ", ".join(r["pending"])
        det = det.replace("|", "/")[:160]
        print(f"| {r['config']} | {r['scenario']} | {r['outcome']} | {r.get('proposals', '')} "
              f"| {r.get('owner_commits', '')} | {r.get('rounds', '')} | {transient(r)} | {det} |")


if __name__ == "__main__":
    main()

"""Summarize SPIKE-016's results.json as markdown. Usage: python3 report16.py RESULTS_DIR"""

import json
import os
import sys


def short(r):
    o = r["outcome"]
    if o == "git conflict":
        files = r.get("conflict_files", [])
        return f"conflict: {len(files)} file(s), {r.get('conflict_lines')} lines"
    if o.startswith("clean"):
        bad = r.get("stale", 0) + r.get("mixed_model", 0)
        extra = f" ({bad} stale or mixed, {r.get('detected')} detected)" if bad else ""
        miss = f", {r['cache_misses']} recomputed" if r.get("cache_misses") is not None else ""
        return o + extra + miss
    return o


def main():
    d = json.load(open(os.path.join(sys.argv[1], "results.json")))
    print(f"N = {d['n']} documents, {d['dim']} dimensions, F32.\n")
    print("## Merge scenarios\n")
    sids = ["F1", "F1t", "F2", "F3", "F4"]
    print("| Layout | " + " | ".join(sids) + " |")
    print("| --- |" + " --- |" * len(sids))
    by = {}
    for r in d["results"]:
        by.setdefault(r["layout"], {})[r["scenario"]] = r
    for lay, rs in by.items():
        print(f"| {lay} | " + " | ".join(short(rs[s]) for s in sids) + " |")
    print("\n## Size, diffs and line tools\n")
    print("| Layout | Files | Lines | Bytes | Vector share | Lines over 100 | Pack after base | Pack after one re-embedding "
          "| Diff of 10 text edits (lines, bytes) | grep hits per absent 3-letter token | Vectors identical after normalize |")
    print("| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |")
    for t in d["tools"]:
        b = by[t["layout"]]["F1"]["b_diff"]
        rt = t.get("vectors_roundtrip")
        rts = f"{rt['identical']} of {rt['vectors']}" if rt else "–"
        print(f"| {t['layout']} | {t['files']} | {t['lines']} | {t['bytes']:,} | {t['vector_share']:.0%} "
              f"| {t['lines_over_width']} | {t['pack_base']:,} | {t['pack_after_reembed']:,} "
              f"| {b['lines']}, {b['bytes']:,} | {t['grep_false_hits_per_token']} | {rts} |")
    s = d.get("scale_1536")
    if s:
        print(f"\n## At {s['dim']} dimensions\n")
        for t in s["tools"]:
            print(f"- {t['layout']}: {t['bytes']:,} bytes, pack {t['pack_base']:,} after base and "
                  f"{t['pack_after_reembed']:,} after one re-embedding; grep hits per absent token "
                  f"{t['grep_false_hits_per_token']}.")


if __name__ == "__main__":
    main()

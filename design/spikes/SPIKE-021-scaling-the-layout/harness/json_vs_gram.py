"""JSON against gram on the SPIKE-021 graph: bytes per element (raw and gzip) and the parse time of one
JSON document. usage (from the directory holding s21/): json_vs_gram.py N nNk  (e.g. 1000000 n1m)
The gram side reads s21/<nNk>/f4096/*.gram written by gen21.py."""
import json, sys, time, gzip, resource, os, glob, subprocess
n = int(sys.argv[1]); half = n // 2
city = ["Malmo", "Oslo", "Leeds", "Lyon", "Porto", "Turku", "Gent", "Graz"]
nodes = [{"id": f"p{i:08d}", "labels": ["Person"], "properties": {"age": 20 + i % 60, "city": city[i % 8], "n": i, "name": f"Ada {i}"}} for i in range(half)]
rels = [{"id": f"p{i:08d}~0", "type": "KNOWS", "start": f"p{i:08d}", "end": f"p{(i*7919+13)%half:08d}", "properties": {"since": 1990 + i % 35}} for i in range(half)]
doc = json.dumps({"nodes": nodes, "relationships": rels}, separators=(",", ":"))
pretty = json.dumps({"nodes": nodes, "relationships": rels}, indent=1)
jsonl = "".join(json.dumps(x, separators=(",", ":")) + "\n" for x in nodes + rels)
gram = b"".join(open(f, "rb").read() for f in sorted(glob.glob(f"s21/{sys.argv[2]}/f4096/*.gram")))
for name, data in [("gram (partition files)", gram), ("JSON compact", doc.encode()), ("JSON indented", pretty.encode()), ("JSONL", jsonl.encode())]:
    print(f"{name:24s} {len(data)/n:6.1f} B/element  gzip {len(gzip.compress(data, 6))/n:5.1f} B/element")
open("/tmp/doc.json", "w").write(doc)
t = time.perf_counter(); d = json.load(open("/tmp/doc.json")); dt = time.perf_counter() - t
print(f"json.load of one {len(doc)/1e6:.0f} MB document: {dt:.2f} s, peak RSS {resource.getrusage(resource.RUSAGE_SELF).ru_maxrss/1e6:.2f} GB (includes the data built above)")

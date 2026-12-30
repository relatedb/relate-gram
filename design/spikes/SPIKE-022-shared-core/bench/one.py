"""One measurement: python one.py pure|core FILE... Prints first and second call, and a hash."""
import hashlib, json, sys, time

engine, paths = sys.argv[1], sys.argv[2:]
texts = [open(p, encoding="utf-8").read() for p in paths]
if engine == "pure":
    import relate_gram

    def run():
        r = relate_gram.merge(texts)
        return r.has_errors(), r.text
else:
    import gramcore_py

    def run():
        diagnostics, text = gramcore_py.merge(texts)
        return any(d[2] for d in diagnostics), text

times = []
for _ in range(2):
    a = time.perf_counter()
    errors, text = run()
    times.append(time.perf_counter() - a)
assert not errors
print(json.dumps({"first": times[0], "second": times[1], "hash": hashlib.sha256(text.encode()).hexdigest()}))

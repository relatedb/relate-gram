import glob, os, re, sys, gzip
src, dst = sys.argv[1], sys.argv[2]
os.makedirs(dst, exist_ok=True)
node = re.compile(r'^\((?P<id>[^:{ ]+)(?P<lab>(?::\w+)*) \{(?P<props>.*)\}\)$')
rel = re.compile(r'^\((?P<s>[^)]+)\)-\[`?(?P<id>[^`:]+)`?:(?P<t>\w+) \{(?P<props>.*)\}\]->\((?P<d>[^)]+)\)$')
sym = re.compile(r'"([A-Za-z_][A-Za-z0-9_]*)"$')
def bare(item):
    # canonical value text (ADR-013): a string that is a symbol is written bare
    k, v = item.split(': ', 1)
    m = sym.match(v)
    return f"{k}: {m.group(1)}" if m else item
def props(text):
    items = [bare(p.strip()) for p in re.split(r', (?=\w+: )', text)]
    return sorted(items, key=lambda s: s.split(':')[0])
def block(head, ps, tail):
    if not ps: return head + tail
    body = [f"  {ps[0]}"] + [f"  , {p}" for p in ps[1:]]
    return "\n".join([head + " {"] + body + ["}" + tail])
total = 0
for f in sorted(glob.glob(src + "/*.gram")):
    out = []
    for line in open(f).read().splitlines():
        m = node.match(line)
        if m: out.append(block(f"({m['id']}{m['lab']}", props(m['props']), ")")); continue
        m = rel.match(line)
        assert m, line
        rid = m['id']; q = f"`{rid}`" if not re.fullmatch(r'\w+', rid) else rid
        out.append(block(f"({m['s']})-[{q}:{m['t']}", props(m['props']), f"]->({m['d']})"))
    text = "\n\n".join(out) + "\n"
    open(os.path.join(dst, os.path.basename(f)), "w").write(text)
    total += len(text)
print("bytes", total)

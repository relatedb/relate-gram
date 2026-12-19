"""SPIKE-016: opaque values (vectors) inline in gram, against vectors beside the files.

Usage: python3 run16.py RELATE_GRAM WORKDIR [N] [DIM]

N documents, each with a name, a text and a vector computed from the text by a "model". The model is
a stand-in: a seeded random vector from a hash of (model, text), so it is deterministic and instant.
Vectors are gram `embedding` values (ADR-014): base64 of a SafeTensors buffer of F32.

Layouts (one is "+driver": the line layout with SPIKE-014's merge driver installed):
  line            one element per line, the vector last on the line
  line-bare       the same without provenance (no vec_model, vec_src)
  wrapped         a line-width limit of 100: a property that would pass it goes on its own indented
                  line, so the vector is always a line of its own after the readable part
  element-files   one file per element, one property per line, a blank line between properties
  vector-graph    vectors as Embedding nodes in a file of their own, each linked to its document
  cache           no vectors in git: an index declaration names the model; vectors are computed on
                  read into an ignored cache keyed by model and source hash
Every layout except line-bare records provenance: the model and a hash of the source text.
"""

import base64
import hashlib
import json
import os
import random
import re
import shutil
import struct
import subprocess
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "..", "SPIKE-010-merge-baseline", "harness"))

import model  # noqa: E402
import run as base_run  # noqa: E402

RELATE_GRAM = None
DIM = 384
WIDTH = 100
WORDS = ("graph node edge merge branch model vector text query index file line tool agent owner proposal "
         "review commit diff label property value schema record pattern path bridge cache hash check").split()
DRIVER16 = os.path.join(HERE, "driver16.py")


# ---- vectors --------------------------------------------------------------------------------------------

def src_hash(text):
    return hashlib.sha1(text.encode()).hexdigest()[:8]


def embed(model_name, text, dim=None):
    dim = dim or DIM
    r = random.Random(hashlib.sha256(f"{model_name}|{text}".encode()).digest())
    vals = [r.uniform(-1, 1) for _ in range(dim)]
    head = json.dumps({"embedding": {"dtype": "F32", "shape": [dim], "data_offsets": [0, 4 * dim]}},
                      separators=(",", ":")).encode()
    head += b" " * ((8 - len(head) % 8) % 8)
    return base64.b64encode(struct.pack("<Q", len(head)) + head + struct.pack(f"<{dim}f", *vals)).decode()


class Emb(str):
    """An embedding value, written as embedding`...`."""


def fmt(v):
    if isinstance(v, Emb):
        return f"embedding`{v}`"
    return model.fmt_value(v)


# ---- the data -------------------------------------------------------------------------------------------

def make_docs(n, seed=7):
    r = random.Random(seed)
    docs = {}
    for k in range(n):
        i = f"n{k:05d}"
        docs[i] = {"name": f"Doc {k}", "text": " ".join(r.choice(WORDS) for _ in range(8))}
    return docs


class State:
    """Documents, the vector of each (model, source hash, value), and the declared model."""

    def __init__(self, docs, vecs, declared):
        self.docs, self.vecs, self.declared = docs, vecs, declared

    @staticmethod
    def base(n, m="m1"):
        docs = make_docs(n)
        vecs = {i: {"model": m, "src": src_hash(d["text"]), "vec": embed(m, d["text"])} for i, d in docs.items()}
        return State(docs, vecs, m)

    def copy(self):
        return State({i: dict(d) for i, d in self.docs.items()}, {i: dict(v) for i, v in self.vecs.items()},
                     self.declared)


# ---- layouts ----------------------------------------------------------------------------------------------

def readable(i, d, v, prov):
    props = {"id": i, "name": d["name"], "text": d["text"]}
    if prov and v:
        props.update({"vec_model": v["model"], "vec_src": v["src"]})
    return props


def items_text(props):
    return [f"{k}: {fmt(v)}" for k, v in props.items()]


def line_of(i, props):
    return f"({i}:Doc {{{', '.join(items_text(props))}}})"


def wrapped_of(i, props):
    items = items_text(props)
    head, out, wrapping = f"({i}:Doc {{", [], False
    cur = head
    for n, it in enumerate(items):
        last = n == len(items) - 1
        piece = it + ("})" if last else ",")
        if not wrapping and len(cur) + len(piece) + 1 <= WIDTH:
            cur += ("" if cur == head else " ") + piece
        else:
            if not wrapping:
                out.append(cur)
                wrapping = True
            out.append("  " + piece)
    if not wrapping:
        out.append(cur)
    return out


def element_file(i, props):
    items = items_text(props)
    body = []
    for n, it in enumerate(items):
        body.append("  " + it + ("" if n == len(items) - 1 else ","))
        if n < len(items) - 1:
            body.append("")
    return "\n".join([f"({i}:Doc {{"] + body + ["})"]) + "\n"


class Layout:
    def __init__(self, name, prov=True, driver=False):
        self.name, self.prov, self.driver = name, prov, driver

    def files(self, st):
        """{path: text} for everything tracked."""
        kind = self.name
        out = {}
        if kind in ("line", "line-bare"):
            out["data.gram"] = "".join(
                line_of(i, {**readable(i, d, st.vecs.get(i), self.prov), **(
                    {"vec": Emb(st.vecs[i]["vec"])} if i in st.vecs else {})}) + "\n"
                for i, d in sorted(st.docs.items()))
        elif kind == "wrapped":
            out["data.gram"] = "".join(
                "\n".join(wrapped_of(i, {**readable(i, d, st.vecs.get(i), True), **(
                    {"vec": Emb(st.vecs[i]["vec"])} if i in st.vecs else {})})) + "\n"
                for i, d in sorted(st.docs.items()))
        elif kind == "element-files":
            for i, d in st.docs.items():
                props = {**readable(i, d, st.vecs.get(i), True)}
                if i in st.vecs:
                    props["vec"] = Emb(st.vecs[i]["vec"])
                out[f"docs/{i}.gram"] = element_file(i, props)
        elif kind == "vector-graph":
            out["data.gram"] = "".join(line_of(i, readable(i, d, None, False)) + "\n" for i, d in sorted(st.docs.items()))
            out["vectors.gram"] = "".join(
                f"(v.{i}:Embedding {{model: {v['model']}, src: {fmt(v['src'])}, vec: {fmt(Emb(v['vec']))}}})"
                f"-[:EMBEDS]->({i})\n" for i, v in sorted(st.vecs.items()))
        elif kind == "cache":
            out["data.gram"] = "".join(line_of(i, readable(i, d, None, False)) + "\n" for i, d in sorted(st.docs.items()))
            out["vector-index.gram"] = (f"(index.docs:VectorIndex {{label: Doc, property: text, "
                                        f"model: {st.declared}, dim: {DIM}}})\n")
            out[".gitignore"] = ".vectors/\n"
        return out

    def write(self, repo, st):
        tracked = set(self.tracked(repo))
        want = self.files(st)
        for p in tracked - set(want):
            os.remove(os.path.join(repo, p))
        for p, text in want.items():
            full = os.path.join(repo, p)
            os.makedirs(os.path.dirname(full), exist_ok=True)
            if not os.path.exists(full) or open(full).read() != text:
                open(full, "w").write(text)

    def tracked(self, repo):
        out = []
        for d, dirs, files in os.walk(repo):
            dirs[:] = [x for x in dirs if x not in (".git", ".vectors")]
            for f in files:
                if f != ".gitattributes":
                    out.append(os.path.relpath(os.path.join(d, f), repo))
        return out

    def gram_text(self, repo):
        return "".join(open(os.path.join(repo, p)).read() for p in sorted(self.tracked(repo)) if p.endswith(".gram"))

    # ---- reading back ------------------------------------------------------------------------------

    def read(self, repo):
        """State as the files hold it, or raise. For the cache, vectors are computed on read."""
        text = self.gram_text(repo)
        blocks = collapse(text)
        docs, vecs, declared = {}, {}, None
        for b in blocks:
            m = re.match(r"^\(index\.docs:VectorIndex \{.*model: (\w+)", b)
            if m:
                declared = m.group(1)
                continue
            m = re.match(r"^\(v\.(\w+):Embedding \{(.*)\}\)-\[:EMBEDS\]->\((\w+)\)$", b)
            if m:
                p = parse_props(m.group(2))
                vecs[m.group(3)] = {"model": p["model"], "src": p["src"], "vec": p["vec"]}
                continue
            m = re.match(r"^\((\w+):Doc \{(.*)\}\)$", b)
            if not m:
                raise ValueError(f"cannot read: {b[:80]}")
            p = parse_props(m.group(2))
            docs[m.group(1)] = {"name": p["name"], "text": p["text"]}
            if "vec" in p:
                vecs[m.group(1)] = {"model": p.get("vec_model"), "src": p.get("vec_src"), "vec": p["vec"]}
        st = State(docs, vecs, declared)
        if self.name == "cache":
            st.misses = fill_cache(repo, st)
        return st


def collapse(text):
    blocks, cur = [], []
    for line in text.splitlines():
        if not line.strip():
            continue
        if line.startswith("(") and cur:
            blocks.append(" ".join(cur))
            cur = []
        cur.append(line.strip())
    if cur:
        blocks.append(" ".join(cur))
    return blocks


def parse_props(body):
    out = {}
    for m in re.finditer(r'(\w+):\s*(embedding`[^`]*`|"(?:[^"\\]|\\.)*"|[^,]+?)\s*(?:,|$)', body):
        k, v = m.group(1), m.group(2).strip()
        if v.startswith("embedding`"):
            v = v[len("embedding`"):-1]
        elif v.startswith('"'):
            v = json.loads(v)
        out[k] = v
    return out


def fill_cache(repo, st):
    """Compute the declared model's vector for every document not already cached. Returns misses."""
    misses = 0
    for i, d in st.docs.items():
        h = src_hash(d["text"])
        p = os.path.join(repo, ".vectors", st.declared, h)
        if os.path.exists(p):
            vec = open(p).read()
        else:
            misses += 1
            vec = embed(st.declared, d["text"])
            os.makedirs(os.path.dirname(p), exist_ok=True)
            open(p, "w").write(vec)
        st.vecs[i] = {"model": st.declared, "src": h, "vec": vec}
    return misses


LAYOUTS = [Layout("line"), Layout("line-bare", prov=False), Layout("line", driver=True), Layout("wrapped"),
           Layout("element-files"), Layout("vector-graph"), Layout("cache")]


def lname(l):
    return l.name + ("+driver" if l.driver else "")


# ---- scenarios -------------------------------------------------------------------------------------------

def reembed(st, m, ids=None):
    for i in (ids if ids is not None else list(st.docs)):
        d = st.docs[i]
        st.vecs[i] = {"model": m, "src": src_hash(d["text"]), "vec": embed(m, d["text"])}
    st.declared = m


def hand_edit(st, ids):
    """A sed-like edit of the text only: the vectors are not touched."""
    for i in ids:
        st.docs[i]["text"] = st.docs[i]["text"] + " edited"


def tool_edit(st, ids, m):
    """An edit through a tool that recomputes the vectors of what it changes."""
    hand_edit(st, ids)
    for i in ids:
        d = st.docs[i]
        st.vecs[i] = {"model": m, "src": src_hash(d["text"]), "vec": embed(m, d["text"])}


def add_docs(st, k, m):
    r = random.Random(99)
    for n in range(k):
        i = f"x{n:04d}"
        st.docs[i] = {"name": f"New {n}", "text": " ".join(r.choice(WORDS) for _ in range(8))}
        st.vecs[i] = {"model": m, "src": src_hash(st.docs[i]["text"]), "vec": embed(m, st.docs[i]["text"])}


TEN = [f"n{k:05d}" for k in range(5, 1000, 100)]
SCENARIOS = {
    "F1": ("recompute every vector with m2 | hand-edit the text of 10 documents",
           lambda s: reembed(s, "m2"), lambda s: hand_edit(s, TEN), "clean"),
    "F1t": ("recompute every vector with m2 | edit 10 texts through a tool that re-embeds them with m1",
            lambda s: reembed(s, "m2"), lambda s: tool_edit(s, TEN, "m1"), "clean"),
    "F2": ("recompute every vector with m2 | recompute every vector with m3",
           lambda s: reembed(s, "m2"), lambda s: reembed(s, "m3"), "conflict"),
    "F3": ("hand-edit one document's text | nothing",
           lambda s: hand_edit(s, ["n00042"]), lambda s: None, "clean"),
    "F4": ("recompute every vector with m2 | add 10 documents embedded with m1",
           lambda s: reembed(s, "m2"), lambda s: add_docs(s, 10, "m1"), "clean"),
}


def assess(st):
    """Stale: the vector is not the declared (or recorded) model's vector of the current text.
    Detected: provenance shows it (the source hash differs from the text's, or the model differs)."""
    models = {v["model"] for v in st.vecs.values() if v.get("model")}
    target = st.declared or (max(models, key=lambda m: sum(v["model"] == m for v in st.vecs.values()))
                             if models else None)
    stale = detected = mixed = missing = 0
    for i, d in st.docs.items():
        v = st.vecs.get(i)
        if v is None:
            missing += 1
            continue
        h = src_hash(d["text"])
        ok_text = any(v["vec"] == embed(m, d["text"]) for m in ("m1", "m2", "m3"))
        ok_model = (v["vec"] == embed(target, d["text"])) if target else ok_text
        if not ok_model:
            if ok_text:
                mixed += 1
            else:
                stale += 1
            if v.get("src") is not None and (v["src"] != h or (target and v["model"] != target)):
                detected += 1
    return {"stale": stale, "mixed_model": mixed, "detected": detected, "missing": missing, "model": target}


# ---- git ------------------------------------------------------------------------------------------------

def git(repo, *args, check=True):
    return base_run.git(repo, *args, check=check)


def init_repo(path, layout):
    shutil.rmtree(path, ignore_errors=True)
    os.makedirs(path)
    git(path, "init", "-q", "-b", "main")
    git(path, "config", "user.name", "spike")
    git(path, "config", "user.email", "spike@example.invalid")
    git(path, "config", "merge.conflictstyle", "merge")
    if layout.driver:
        open(os.path.join(path, ".gitattributes"), "w").write("*.gram merge=gram\n")
        git(path, "config", "merge.gram.driver",
            f"python3 {DRIVER16} --layout line --renames exact %O %A %B %P")


def commit(repo, msg):
    git(repo, "add", "-A")
    git(repo, "commit", "-q", "--allow-empty", "-m", msg)


def pack_bytes(repo):
    git(repo, "gc", "-q", "--aggressive", "--prune=now")
    out = git(repo, "count-objects", "-v").stdout
    kb = dict(l.split(": ") for l in out.strip().splitlines())
    return int(kb["size-pack"]) * 1024 + int(kb["size"]) * 1024


def check_valid(layout, repo):
    path = repo + "-joined.gram"
    open(path, "w").write(layout.gram_text(repo))
    p = subprocess.run([RELATE_GRAM, "check", path], capture_output=True, text=True)
    errs = re.findall(r"^error\[([^\]]+)\]", p.stdout + p.stderr, re.M)
    return errs


def run_scenario(layout, sid, root, base_state):
    title, fa, fb, expect = SCENARIOS[sid]
    repo = os.path.join(root, lname(layout), sid)
    init_repo(repo, layout)
    layout.write(repo, base_state)
    commit(repo, "base")
    if layout.name == "cache":  # the reader's clone has the base vectors cached
        layout.read(repo)
    res = {"layout": lname(layout), "scenario": sid, "expect": expect}
    for side, f in (("a", fa), ("b", fb)):
        git(repo, "checkout", "-q", "-b", side, "main")
        st = base_state.copy()
        f(st)
        layout.write(repo, st)
        commit(repo, side)
        if side == "b":
            res["b_diff"] = diff_size(repo, "main", "b")
        else:
            res["a_diff"] = diff_size(repo, "main", "a")
    git(repo, "checkout", "-q", "a")
    t = time.time()
    m = git(repo, "merge", "-q", "--no-edit", "b", check=False)
    res["merge_seconds"] = round(time.time() - t, 2)
    if m.returncode != 0:
        files, hunks, lines = base_run.conflict_stats(repo)
        res.update(outcome="git conflict", conflict_files=files, conflict_hunks=hunks, conflict_lines=lines)
        return res
    errs = check_valid(layout, repo)
    if errs:
        res.update(outcome="check fails", detail=sorted(set(errs)))
        return res
    t = time.time()
    st = layout.read(repo)
    res["read_seconds"] = round(time.time() - t, 2)
    res["cache_misses"] = getattr(st, "misses", None)
    a = assess(st)
    res.update(a)
    bad = a["stale"] + a["mixed_model"]
    if bad == 0:
        res["outcome"] = "clean and fresh"
    elif a["detected"] == bad:
        res["outcome"] = "clean, stale detected"
    else:
        res["outcome"] = "clean, stale silent"
    return res


def diff_size(repo, x, y):
    stat = git(repo, "diff", "--numstat", x, y).stdout.split("\n")
    lines = sum(int(a) + int(b) for a, b, *_ in (l.split("\t") for l in stat if l and l[0].isdigit()))
    text = git(repo, "diff", x, y).stdout
    return {"files": len([l for l in stat if l]), "lines": lines, "bytes": len(text)}


# ---- line tools and size ---------------------------------------------------------------------------------

def line_tools(layout, root, st):
    repo = os.path.join(root, lname(layout), "_tools")
    init_repo(repo, layout)
    layout.write(repo, st)
    commit(repo, "base")
    files = [p for p in layout.tracked(repo) if p.endswith(".gram")]
    texts = {p: open(os.path.join(repo, p)).read() for p in files}
    lines = [l for t in texts.values() for l in t.splitlines()]
    total = sum(len(t) for t in texts.values())
    vec_bytes = sum(len(m) for t in texts.values() for m in re.findall(r"embedding`[^`]*`", t))
    # grep for short tokens absent from the readable text: every hit is inside a vector
    r = random.Random(5)
    tokens = []
    while len(tokens) < 40:
        tk = "".join(r.choice("abcdefghijklmnopqrstuvwxyz") for _ in range(3))
        if not any(tk in w for w in WORDS) and tk not in "doc name text edited vec model src index label":
            tokens.append(tk)
    false_hits = sum(sum(1 for l in lines if tk in l) for tk in tokens) / len(tokens)
    long_lines = sum(1 for l in lines if len(l) > WIDTH)
    size0 = pack_bytes(repo)
    st2 = st.copy()
    reembed(st2, "m2")
    layout.write(repo, st2)
    commit(repo, "re-embed")
    size1 = pack_bytes(repo)
    t = time.time()
    git(repo, "log", "-p", "-1")
    logp = round(time.time() - t, 3)
    # canonical stability: load and export through relate-gram; are the vectors byte-identical?
    stable = None
    if layout.name in ("line", "line-bare"):
        stable = vectors_roundtrip(repo, layout)
    return {"layout": lname(layout), "files": len(files), "lines": len(lines), "bytes": total,
            "vector_share": round(vec_bytes / total, 3) if total else 0, "lines_over_width": long_lines,
            "grep_false_hits_per_token": round(false_hits, 1), "pack_base": size0,
            "pack_after_reembed": size1, "git_log_p_seconds": logp, "vectors_roundtrip": stable}


def vectors_roundtrip(repo, layout):
    path = repo + "-joined.gram"
    open(path, "w").write(layout.gram_text(repo))
    p = subprocess.run([RELATE_GRAM, "normalize", path], capture_output=True, text=True)
    text = p.stdout
    a = set(re.findall(r"embedding`([^`]*)`", open(path).read()))
    b = set(re.findall(r"embedding`([^`]*)`", text))
    return {"vectors": len(a), "identical": len(a & b), "rc": p.returncode, "err": p.stderr.strip()[:200]}


def main():
    global RELATE_GRAM, DIM
    RELATE_GRAM, root = (os.path.abspath(a) for a in sys.argv[1:3])
    n = int(sys.argv[3]) if len(sys.argv) > 3 else 1000
    DIM = int(sys.argv[4]) if len(sys.argv) > 4 else 384
    only = sys.argv[5].split(",") if len(sys.argv) > 5 else None
    base_state = State.base(n)
    results, tools = [], []
    for layout in LAYOUTS:
        if only and lname(layout) not in only:
            continue
        tools.append(line_tools(layout, root, base_state))
        print(json.dumps(tools[-1]), flush=True)
        for sid in SCENARIOS:
            try:
                r = run_scenario(layout, sid, root, base_state)
            except Exception:  # noqa: BLE001
                import traceback
                r = {"layout": lname(layout), "scenario": sid, "outcome": "HARNESS ERROR",
                     "detail": traceback.format_exc()[-500:]}
            results.append(r)
            print(f"{lname(layout):16} {sid:4} {r['outcome']:22} "
                  + " ".join(f"{k}={r[k]}" for k in ("stale", "mixed_model", "detected", "conflict_files",
                                                      "conflict_lines", "cache_misses", "merge_seconds")
                             if r.get(k) is not None) + f" {r.get('detail', '')}"[:200], flush=True)
    json.dump({"n": n, "dim": DIM, "results": results, "tools": tools},
              open(os.path.join(root, "results.json"), "w"), indent=1)


if __name__ == "__main__":
    main()

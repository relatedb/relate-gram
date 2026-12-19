"""gram layouts for SPIKE-011, edited as a person (or a careful tool) would edit them.

Reuses SPIKE-010's harness (model, scenarios, runner). A layout is a set of choices:
  lines    "line": one element per line; "props": one property per line, commas after each property
           except the last (conventional, since gram has no trailing comma); "props-lead": one property
           per line with a leading comma, so the first property line never changes when one is added
  sep      the text between two elements in a file: "\\n" (none) or "\\n\\n" (a blank line)
  order    "id": elements sorted by identifier, nodes before relationships;
           "hash": sorted by a hash of the identifier, nodes before relationships;
           "grouped": nodes by identifier, each followed by its outgoing relationships
  files    "one": one file; "element": one file per element; "node": one file per node, holding the
           node and its outgoing relationships

An edit replaces the blocks of the elements an operation touches, inserts new blocks at their place in
the order, and removes deleted ones. Every other byte stays as it was, so the diff is the minimal edit.
"""

import hashlib
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "..", "SPIKE-010-merge-baseline", "harness"))

import model  # noqa: E402
import run as base_run  # noqa: E402


def h(s):
    return hashlib.sha1(s.encode()).hexdigest()[:10]


def props_items(props, keys="set"):
    """`id` first, then the rest in the order they were set (as relate-gram's export writes them),
    or sorted by key."""
    items = [("id", props["id"])] if "id" in props else []
    rest = [(k, v) for k, v in props.items() if k != "id"]
    return items + (sorted(rest) if keys == "sorted" else rest)


def record_lines(props, style, keys="set", spaced=False):
    items = props_items(props, keys)
    if not items:
        return [""], ""
    vals = [f"{k}: {model.fmt_value(v)}" for k, v in items]
    if style == "props":
        body = [f"  {v}," for v in vals[:-1]] + [f"  {vals[-1]}"]
    else:  # props-lead
        body = [f"  {vals[0]}"] + [f"  , {v}" for v in vals[1:]]
    if spaced:
        body = [x for line in body for x in ("", line)][1:]
    return body, None


def render(kind, key, el, lines, keys="set", spaced=False):
    """The lines of one element's block."""
    if lines == "line":
        return [model.node_line(key, el) if kind == "node" else model.rel_line(key, el)]
    body, _ = record_lines(el["props"], lines, keys, spaced)
    if kind == "node":
        head = f"({key}{''.join(':' + l for l in el['labels'])}"
        return [head + " {"] + body + ["})"] if el["props"] else [head + ")"]
    ident = "" if model.anon(key) else key
    head = f"({el['src']})-[{ident}:{el['type']}"
    tail = f"]->({el['dst']})"
    return [head + " {"] + body + ["}" + tail] if el["props"] else [head + tail]


class Layout:
    def __init__(self, name, lines="line", sep="\n", order="id", files="one", keys="set", spaced=False):
        self.name, self.lines, self.sep, self.order, self.files = name, lines, sep, order, files
        self.keys, self.spaced = keys, spaced  # property order; a blank line between properties

    # ---- where each element lives ----------------------------------------------------------------

    def rel_key(self, rid, r):
        return rid if not model.anon(rid) else "_" + h(f"{r['src']}|{r['type']}|{r['dst']}")

    def file_of(self, kind, key, el):
        if self.files == "one":
            return "data.gram"
        if self.files == "element":
            return f"{'nodes' if kind == 'node' else 'rels'}/{key}.gram"
        return f"nodes/{key if kind == 'node' else el['src']}.gram"

    def sort_key(self, kind, key, el):
        if self.order == "grouped":
            return (key, 0, "") if kind == "node" else (el["src"], 1, key)
        k = h(key) if self.order == "hash" else key
        return (0 if kind == "node" else 1, k)

    def blocks(self, graph):
        """Every element as (file, sort key, element key, lines)."""
        out = []
        for i, n in graph["nodes"].items():
            out.append((self.file_of("node", i, n), self.sort_key("node", i, n), ("node", i),
                        render("node", i, n, self.lines, self.keys, self.spaced)))
        for rid, r in graph["rels"].items():
            k = self.rel_key(rid, r)
            out.append((self.file_of("rel", k, r), self.sort_key("rel", k, r), ("rel", k),
                        render("rel", rid, r, self.lines, self.keys, self.spaced)))
        return out

    # ---- files on disk -----------------------------------------------------------------------------

    def write_all(self, repo, graph):
        by_file = {}
        for f, sk, key, lines in sorted(self.blocks(graph), key=lambda b: (b[0], b[1])):
            by_file.setdefault(f, []).append((key, lines))
        for f, blocks in by_file.items():
            self._write(repo, f, blocks)

    def _write(self, repo, f, blocks):
        p = os.path.join(repo, f)
        os.makedirs(os.path.dirname(p), exist_ok=True)
        open(p, "w").write(self.sep.join("\n".join(lines) for _, lines in blocks) + "\n")

    def write_base(self, repo, graph, ops):
        self.write_all(repo, model.apply(model.empty(), ops))
        self._state = {}

    def apply(self, repo, graph, ops):
        """Minimal edits: keep the current files' blocks, change only those whose text changes."""
        before = {b[2]: b for b in self.blocks(graph)}
        after_graph = self.next_graph(graph, ops)
        after = {b[2]: b for b in self.blocks(after_graph)}
        # Renames move nothing: the renamed node's block replaces the old one where it stood.
        renames = {("node", op[1]): ("node", op[2]) for op in ops if op[0] == "rename"}
        touched_files = {b[0] for b in before.values()} | {b[0] for b in after.values()}
        for f in sorted(touched_files):
            current = self._read_blocks(repo, f, before)
            new_blocks = []
            for key, lines in current:
                key2 = renames.get(key, key)
                if key2 in after and after[key2][0] == f:
                    new_blocks.append((key2, after[key2][3]))
                elif key in after and after[key][0] == f:
                    new_blocks.append((key, after[key][3]))
                # otherwise the element was deleted or moved out of this file
            present = {k for k, _ in new_blocks}
            for key, b in sorted(after.items(), key=lambda kv: kv[1][1]):
                if b[0] != f or key in present:
                    continue
                pos = next((n for n, (k, _) in enumerate(new_blocks) if after[k][1] > b[1]), len(new_blocks))
                new_blocks.insert(pos, (key, b[3]))
            p = os.path.join(repo, f)
            if new_blocks:
                self._write(repo, f, new_blocks)
            elif os.path.exists(p):
                os.remove(p)

    def next_graph(self, graph, ops):
        """The graph after a branch's operations, as the files should hold it (a hook for SPIKE-012)."""
        return model.apply(graph, ops)

    def _read_blocks(self, repo, f, before):
        """The file's blocks in their current order, keyed by element."""
        p = os.path.join(repo, f)
        if not os.path.exists(p):
            return []
        order = {tuple(b[3]): k for k, b in before.items() if b[0] == f}
        text = open(p).read().rstrip("\n")
        if not text:
            return []
        chunks = []
        if self.sep in ("\n\n", "\n\n\n"):
            chunks = [c.split("\n") for c in text.split(self.sep)]
        else:
            cur = []
            for line in text.split("\n"):
                if line.startswith("(") and cur:
                    chunks.append(cur)
                    cur = []
                cur.append(line)
            chunks.append(cur)
        out = []
        for c in chunks:
            key = order.get(tuple(c))
            if key is None:
                raise RuntimeError(f"{f}: block not recognized: {c}")
            out.append((key, c))
        return out

    def gram_text(self, repo):
        """All the layout's files joined, as `cat` would join them."""
        parts = []
        for d, _, files in sorted(os.walk(repo)):
            if "/.git" in d:
                continue
            for name in sorted(files):
                if name.endswith(".gram"):
                    parts.append(open(os.path.join(d, name)).read())
        return "".join(parts)

    def read(self, repo):
        joined = repo + "-joined.gram"
        open(joined, "w").write(self.gram_text(repo))
        p = base_run.sh([base_run.TOOL, "gram-dump", joined], repo, check=False)
        if p.returncode != 0:
            return None, p.stderr.strip()
        return model.parse_export(p.stdout), ""


LAYOUTS = [
    Layout("line"),
    Layout("line-hash", order="hash"),
    Layout("line-spaced", sep="\n\n"),
    Layout("line-spaced-hash", sep="\n\n", order="hash"),
    Layout("line-grouped-spaced", sep="\n\n", order="grouped"),
    Layout("props", lines="props", sep="\n\n"),
    Layout("props-lead", lines="props-lead", sep="\n\n"),
    Layout("props-lead-hash", lines="props-lead", sep="\n\n", order="hash"),
    Layout("props-sorted", lines="props", sep="\n\n", keys="sorted"),
    Layout("props-lead-sorted", lines="props-lead", sep="\n\n", keys="sorted"),
    Layout("props-lead-sorted-spaced", lines="props-lead", sep="\n\n\n", keys="sorted", spaced=True),
    Layout("file-per-element", files="element"),
    Layout("file-per-node", files="node", order="grouped"),
    Layout("file-per-element-props", lines="props-lead", files="element", keys="sorted", spaced=True),
]

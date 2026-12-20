"""E4: repartition 256 -> 4096 with real git; and merging a branch edited under the old layout into the repartitioned branch."""
import re, hashlib, os, random, shutil, subprocess, sys, tempfile
N = 50000
def sh(*a, cwd, ok=(0,)):
    p = subprocess.run(a, cwd=cwd, capture_output=True, text=True)
    return p
def h(i): return hashlib.sha1(f"n{i}".encode()).hexdigest()
def render(ids_props):  # ids_props: id -> props dict; sorted, one prop per line
    return "".join(f"({i} {{\n  name: \"{p}\",\n  n: {j}\n}})\n" for i, (p, j) in sorted(ids_props.items()))
def write_layout(root, data, width):
    shutil.rmtree(root, ignore_errors=True) if False else None
    for f in os.listdir(root):
        if f != ".git":
            shutil.rmtree(os.path.join(root, f)) if os.path.isdir(os.path.join(root, f)) else os.remove(os.path.join(root, f))
    groups = {}
    for i, v in data.items():
        groups.setdefault(i[:width], {})[i] = v
    for k, g in groups.items():
        d = os.path.join(root, k[:2]) if width == 3 else root
        os.makedirs(d, exist_ok=True)
        open(os.path.join(d, k[2:] + "x.gram" if width == 3 else k + ".gram"), "w").write(render(g))
    return len(groups)
def main():
    tmp = tempfile.mkdtemp()
    r = random.Random(3)
    data = {f"x{h(i)[:10]}": (f"name{i}", i) for i in range(N)}
    # layout A: 256 files by hash byte 1-2 of the sha after x -> use positions 1..2; layout B: positions 1..3 under dir
    data = {("x" + h(i)[:10]): (f"name{i}", i) for i in range(N)}
    def key(i, w): return i[1:1 + w]
    def lay(root, w):
        for f in os.listdir(root):
            if f != ".git":
                p = os.path.join(root, f); shutil.rmtree(p) if os.path.isdir(p) else os.remove(p)
        groups = {}
        for i, v in data.items(): groups.setdefault(key(i, w), {})[i] = v
        for k, g in groups.items():
            path = os.path.join(root, k[:2], k[2:] + ".gram") if w == 3 else os.path.join(root, k + ".gram")
            os.makedirs(os.path.dirname(path), exist_ok=True)
            open(path, "w").write(render(g))
        return len(groups)
    g = os.path.join(tmp, "repo"); os.makedirs(g)
    sh("git", "init", "-q", "-b", "main", cwd=g)
    sh("git", "config", "user.email", "a@b", cwd=g); sh("git", "config", "user.name", "t", cwd=g)
    print("256-layout files:", lay(g, 2))
    sh("git", "add", "-A", cwd=g); sh("git", "commit", "-qm", "base", cwd=g)
    sh("git", "gc", "-q", cwd=g)
    size0 = int(subprocess.run(["du", "-sk", g + "/.git"], capture_output=True, text=True).stdout.split()[0])
    # branch with 100 edits under the old layout
    sh("git", "checkout", "-qb", "edits", cwd=g)
    ids = r.sample(sorted(data), 100)
    for i in ids:
        p = os.path.join(g, key(i, 2) + ".gram")
        s = open(p).read().replace(f"name{data[i][1]}\"", f"renamed{data[i][1]}\"", 1)
        open(p, "w").write(s)
    sh("git", "commit", "-qam", "edits", cwd=g)
    files_edited = len({key(i, 2) for i in ids})
    # main repartitioned to 4096
    sh("git", "checkout", "-q", "main", cwd=g)
    print("4096-layout files:", lay(g, 3))
    sh("git", "add", "-A", cwd=g); sh("git", "commit", "-qm", "repartition", cwd=g)
    stat = sh("git", "diff", "--shortstat", "HEAD~1", "HEAD", cwd=g).stdout.strip()
    sh("git", "gc", "-q", cwd=g)
    size1 = int(subprocess.run(["du", "-sk", g + "/.git"], capture_output=True, text=True).stdout.split()[0])
    mt = sh("git", "merge", "--no-commit", "--no-ff", "edits", cwd=g)
    names = sh("git", "diff", "--name-only", "--diff-filter=U", cwd=g).stdout.split()
    kinds = {}
    for l in mt.stdout.splitlines():
        m = re.match(r"CONFLICT \(([^)]*)\)", l)
        if m: kinds[m.group(1)] = kinds.get(m.group(1), 0) + 1
    print(f"edited files under old layout: {files_edited}")
    print(f"repartition commit: {stat}")
    print(f".git size after base gc: {size0} KB; after repartition gc: {size1} KB")
    print(f"merge exit {mt.returncode}; conflicted paths: {len(set(names))}; kinds: {kinds}")
    # same merge when both branches keep the old layout (control)
    subprocess.run(['rm','-rf',tmp])
main()

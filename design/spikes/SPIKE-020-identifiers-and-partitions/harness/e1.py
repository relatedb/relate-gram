"""E1: how evenly do identifier schemes fill 256 and 4,096 partitions, by prefix and by hash."""
import sys
from common import distribution, hash_rule, prefix_k, prefix_rule, topic_graph, NODES
from schemes import ALL


def main():
    topic_of, rels = topic_graph()
    out = ["| Scheme | Target N | Rule | Files used | Empty (hash only) | Largest / mean over files used | Top 1% of files used hold | Names needing escapes |",
           "| --- | --- | --- | --- | --- | --- | --- | --- |"]
    for cls in ALL:
        s = cls(topic_of, rels)
        nodes, rel_ids = s.base()
        ids = nodes  # the nodes' own identifiers; relationships are placed in E3
        for n in (256, 4096):
            k = prefix_k(ids, n)
            for label, rule in ((f"prefix (k={k})", prefix_rule(k)), ("hash", hash_rule(n))):
                d = distribution([rule(i) for i in ids], n, fixed=label == 'hash')
                out.append(f"| {s.name} | {n} | {label} | {d['files']} | {'n/a' if d['empty'] is None else d['empty']} | {d['max_over_mean']:.1f} | "
                           f"{d['top1pct_share'] * 100:.1f}% | {d['unsafe']} |")
    text = "\n".join(out)
    print(text)
    open(sys.path[0] + "/../results/e1.md", "w").write(text + "\n")


main()

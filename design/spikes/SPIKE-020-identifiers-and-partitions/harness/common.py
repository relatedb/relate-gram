"""Shared pieces of the SPIKE-020 harness: a synthetic graph, identifier schemes, partition rules.

Everything is deterministic (fixed seeds) and uses only the standard library.
"""
import bisect
import hashlib
import random
import re
from collections import Counter, defaultdict

NODES = 50_000
RELS = 50_000
TOPICS = 500
PER_TOPIC = NODES // TOPICS  # 100 nodes in each topic

# English initial-letter frequencies (per mille), so readable names are skewed the way real names are.
INITIALS = dict(zip("abcdefghijklmnopqrstuvwxyz",
                    [58, 54, 70, 38, 28, 40, 24, 36, 28, 8, 14, 28, 52, 24, 18, 62, 3, 24, 100, 76, 8, 14, 30, 1, 6, 2]))
CONS = "bcdfghjklmnprstvwz"
VOW = "aeiou"


def rng(seed):
    return random.Random(seed)


def word(r, syllables=None):
    """A pronounceable lower-case word whose first letter follows English initial frequencies."""
    first = r.choices(list(INITIALS), weights=list(INITIALS.values()))[0]
    n = syllables or r.choice([2, 2, 3, 3, 4])
    w = first if first in CONS else first + r.choice(CONS)
    if w[-1] in CONS:
        w += r.choice(VOW)
    while len(w) < 2 * n:
        w += r.choice(CONS) + r.choice(VOW)
    return w


def unique_words(r, n, prefix_ok=None):
    seen, out = set(), []
    while len(out) < n:
        w = word(r)
        if w not in seen:
            seen.add(w)
            out.append(w)
    return out


def sha(s):
    return hashlib.sha1(s.encode()).digest()


def hex_id(r, n=12):
    return "".join(r.choice("0123456789abcdef") for _ in range(n))


# ---- partition rules ------------------------------------------------------------------------------


def key_of(ident):
    """The part of an identifier that decides its partition: an identifier that embeds its parent's
    (`parent~suffix`) is placed by the parent."""
    return ident.split("~", 1)[0]


def prefix_k(idents, n, kmax=16):
    """The k whose prefixes give a number of partitions closest to n (in ratio) among `idents`.
    A prefix rule has no setting for the exact count: the alphabet and the length decide it."""
    import math
    best, best_gap = 1, float("inf")
    for k in range(1, kmax + 1):
        files = len({key_of(i)[:k].lower() for i in idents})
        gap = abs(math.log(files / n))
        if gap < best_gap:
            best, best_gap = k, gap
    return best


def prefix_rule(k):
    return lambda ident: key_of(ident)[:k].lower()


def hash_rule(n):
    # the top bits of SHA-1, so that 4,096 partitions refine 256 (as prefixes do)
    bits = n.bit_length() - 1
    return lambda ident: int.from_bytes(sha(key_of(ident))[:4], "big") >> (32 - bits)


SAFE = re.compile(r"^[a-z0-9_-]+$")


def distribution(parts, n, fixed=True):
    """Balance of `parts` (a list of partition names, one per element).

    `fixed` is true for a rule with a defined universe of n partitions (the hash rule): empty files
    are then n minus the files used, and the mean is over n. A prefix rule has no fixed universe (the
    alphabet and the length decide how many files exist), so its balance is over the files that are
    used, `empty` is None, and the file count may differ from n.
    """
    c = Counter(parts)
    sizes = sorted(c.values(), reverse=True)
    universe = n if fixed else len(c)
    mean = len(parts) / universe
    top = max(1, universe // 100)
    return {
        "files": len(c),
        "empty": max(0, n - len(c)) if fixed else None,
        "max_over_mean": sizes[0] / mean,
        "top1pct_share": sum(sizes[:top]) / len(parts),
        "unsafe": sum(1 for p in c if not SAFE.match(str(p))),
    }


# ---- the graph and its topics ----------------------------------------------------------------------


def topic_graph(seed=1):
    """Nodes 0..NODES-1 in topics of PER_TOPIC; relationships with a source node, 90% inside a topic."""
    r = rng(seed)
    topic_of = [i // PER_TOPIC for i in range(NODES)]
    rels = []  # (source node, target node)
    for _ in range(RELS):
        s = r.randrange(NODES)
        if r.random() < 0.9:
            t = topic_of[s] * PER_TOPIC + r.randrange(PER_TOPIC)
        else:
            t = r.randrange(NODES)
        rels.append((s, t))
    return topic_of, rels

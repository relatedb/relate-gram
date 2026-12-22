"""Identifier schemes: the base graph's identifiers and the way a writer mints new ones."""
import uuid
from common import NODES, RELS, TOPICS, PER_TOPIC, rng, word, unique_words, hex_id

T0 = 1_766_000_000_000  # creation time of the newest base element, in ms (Dec 2025)
YEAR_MS = 365 * 24 * 3600 * 1000


class Scheme:
    name = ""
    # True when concurrent writers mint from the same counter and can mint the same identifier.
    uncoordinated_counter = False

    def __init__(self, topic_of, rels, seed=7):
        self.topic_of, self.rels, self.r = topic_of, rels, rng(seed)
        self.writer_counter = {}

    def base(self):
        raise NotImplementedError

    def mint_node(self, writer, topic):
        raise NotImplementedError

    def mint_rel(self, writer, source_id, topic):
        raise NotImplementedError

    def next(self, writer):
        n = self.writer_counter.get(writer, 0) + 1
        self.writer_counter[writer] = n
        return n


class ReadableTopic(Scheme):
    name = "readable-topic"

    def base(self):
        r = self.r
        self.topic_words = unique_words(r, TOPICS)
        items = unique_words(r, PER_TOPIC * 4)
        nodes = [f"{self.topic_words[i // PER_TOPIC]}_{items[i % PER_TOPIC]}" for i in range(NODES)]
        rels = [f"{self.topic_words[self.topic_of[s]]}_r{n}" for n, (s, _) in enumerate(self.rels)]
        return nodes, rels

    def mint_node(self, writer, topic):
        return f"{self.topic_words[topic]}_{word(self.r)}{self.r.randrange(100)}"

    def mint_rel(self, writer, source_id, topic):
        return f"{self.topic_words[topic]}_r{100000 + self.r.randrange(900000)}"


class ReadableFlat(Scheme):
    name = "readable-flat"

    def base(self):
        r = self.r
        names = unique_words(r, NODES + RELS)
        return names[:NODES], [f"r_{w}" for w in names[NODES:]]

    def mint_node(self, writer, topic):
        return word(self.r) + str(self.r.randrange(1000))

    def mint_rel(self, writer, source_id, topic):
        return "r_" + word(self.r) + str(self.r.randrange(1000))


class Random(Scheme):
    name = "random"

    def base(self):
        return [hex_id(self.r) for _ in range(NODES)], [hex_id(self.r) for _ in range(RELS)]

    def mint_node(self, writer, topic):
        return hex_id(self.r)

    def mint_rel(self, writer, source_id, topic):
        return hex_id(self.r)


class TimeOrdered(Scheme):
    """A 48-bit millisecond timestamp and 20 random bits, as UUIDv7 and ULID do."""
    name = "time-ordered"

    def _id(self, ts):
        return f"{ts:012x}{self.r.getrandbits(20):05x}"

    def base(self):
        ts = lambda: T0 - self.r.randrange(2 * YEAR_MS)
        return [self._id(ts()) for _ in range(NODES)], [self._id(ts()) for _ in range(RELS)]

    def mint_node(self, writer, topic):
        return self._id(T0 + self.r.randrange(24 * 3600 * 1000))  # all writers work the same day

    def mint_rel(self, writer, source_id, topic):
        return self.mint_node(writer, topic)


class WriterPrefixed(Scheme):
    """`p<writer>_<counter>`: 200 earlier writers with skewed activity; new writers have new numbers."""
    name = "writer-prefixed"
    BASE_WRITERS = 200

    def _mk(self, w):
        return f"p{w}_{self.next(w)}"

    def base(self):
        r = self.r
        weights = [1 / (i + 1) for i in range(self.BASE_WRITERS)]
        ws = r.choices(range(self.BASE_WRITERS), weights=weights, k=NODES + RELS)
        ids = [self._mk(w) for w in ws]
        return ids[:NODES], ids[NODES:]

    def mint_node(self, writer, topic):
        return self._mk(self.BASE_WRITERS + writer)

    def mint_rel(self, writer, source_id, topic):
        return self._mk(self.BASE_WRITERS + writer)


class NaturalEmail(Scheme):
    name = "natural-email"
    DOMAINS = ["gmail.com"] * 40 + ["outlook.com"] * 15 + ["yahoo.com"] * 10 + [f"corp{i}.com" for i in range(35)]

    def _email(self):
        return f"{word(self.r)}.{word(self.r)}{self.r.randrange(1000)}@{self.r.choice(self.DOMAINS)}"

    def base(self):
        return [self._email() for _ in range(NODES)], [hex_id(self.r) for _ in range(RELS)]

    def mint_node(self, writer, topic):
        return self._email()

    def mint_rel(self, writer, source_id, topic):
        return hex_id(self.r)


class NaturalUuid(Scheme):
    name = "natural-uuid4"

    def base(self):
        return ([str(uuid.UUID(int=self.r.getrandbits(128), version=4)) for _ in range(NODES)],
                [str(uuid.UUID(int=self.r.getrandbits(128), version=4)) for _ in range(RELS)])

    def mint_node(self, writer, topic):
        return str(uuid.UUID(int=self.r.getrandbits(128), version=4))

    def mint_rel(self, writer, source_id, topic):
        return self.mint_node(writer, topic)


class NaturalIsbn(Scheme):
    """ISBN-13-like keys: almost all start `978-0-` or `978-1-`."""
    name = "natural-isbn"

    def _isbn(self):
        g = self.r.choices(["0", "1", "2", "3"], weights=[55, 35, 6, 4])[0]
        return f"978-{g}-{self.r.randrange(10, 99999):d}-{self.r.randrange(100, 9999):d}-{self.r.randrange(10)}"

    def base(self):
        return [self._isbn() for _ in range(NODES)], [hex_id(self.r) for _ in range(RELS)]

    def mint_node(self, writer, topic):
        return self._isbn()

    def mint_rel(self, writer, source_id, topic):
        return hex_id(self.r)


class Imported(Scheme):
    """`crm:n000123`: a namespace and a sequence number. Concurrent importers count from the same place."""
    name = "imported"
    uncoordinated_counter = True

    def base(self):
        return [f"crm:n{i:06d}" for i in range(NODES)], [f"crm:r{i:06d}" for i in range(RELS)]

    def mint_node(self, writer, topic):
        return f"crm:n{NODES + self.next(writer) - 1:06d}"

    def mint_rel(self, writer, source_id, topic):
        return f"crm:r{RELS + self.next(('r', writer)) - 1:06d}"


ALL = [ReadableTopic, ReadableFlat, Random, TimeOrdered, WriterPrefixed, NaturalEmail, NaturalUuid,
       NaturalIsbn, Imported]

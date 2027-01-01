"""What a gram value becomes in Relate, and what gram has that Relate does not.

Part 1 loads one property of each accepted kind and prints the Relate type it gets, and the text that
comes back on export (where the two differ, something was normalized).
Part 2 checks the constructs gram has but Cypher has no type for, and shows the error and its remedy.

Run: python value_types.py
"""
import relate
from relate_gram import check, export, load

ACCEPTED = [
    ("integer", "42"),
    ("hexadecimal integer", "0x1F"),
    ("float", "1.0"),
    ("float, long", "0.30000000000000004"),
    ("string", '"Ada"'),
    ("boolean", "true"),
    ("array of integers", "[1, 2, 3]"),
    ("empty array", "[]"),
    ("date", "date`2024-01-15`"),
    ("datetime", "datetime`2024-01-15T10:30:00+01:00[Europe/Paris]`"),
    ("duration", "duration`P1Y2M3DT4H`"),
    ("point", "point`SRID=4326;4.9 52.4`"),
    ("uuid", "uuid`123e4567-e89b-12d3-a456-426614174000`"),
    ("text tag (not stored)", "md`# hello`"),
]

REJECTED = [
    ("bare word", "Ada"),
    ("backticked string", "`Ada`"),
    ("unknown tag", "Date`2024-01-15`"),
    ("integer beyond 64 bits", "9223372036854775808"),
    ("exponent notation", "1e3"),
    ("array of mixed kinds", '[1, "a"]'),
    ("range", "1..5"),
    ("measurement", "5kg"),
    ("nested map", "{x: 1}"),
]

print("== Accepted values: the Relate type and what export writes back")
print(f"{'kind':<24}{'gram':<52}{'Relate type':<24}export")
for i, (kind, text) in enumerate(ACCEPTED):
    conn = relate.connect(":memory:")
    report = load(conn, f"(n:T {{v: {text}}})")
    cur = conn.cursor()
    cur.execute("MATCH (n:T) RETURN valueType(n.v) AS t")
    rel_type = cur.fetchall()[0]["t"].removesuffix(" NOT NULL")
    back = [l for l in export(conn).splitlines() if l.startswith("(")][0]
    back = back[back.index("v: ") + 3 : -2]
    note = "  (" + "; ".join(d.code for d in report.diagnostics) + ")" if report.diagnostics else ""
    print(f"{kind:<24}{text:<52}{rel_type:<24}{back}{note}")

print("\n== Rejected values: gram has them, Cypher does not")
for kind, text in REJECTED:
    d = [d for d in check(f"(n:T {{v: {text}}})").diagnostics if d.is_error()][0]
    print(f"{kind}: {text}\n    {d.code}: {d.message}")

# The range of value types, and what is lost

Gram has more kinds of value than Cypher does, and a few ways to write the same value. `value_types.py` shows both
sides with the Python package.

**Accepted** (the first table): each kind of property loads as a Relate type, and export writes the value back.
Where the exported text differs from what you wrote, something was normalized:

- `0x1F` is the integer 31; the spelling is not kept.
- `"Ada"` and the bare word `Ada` are the same string, and export writes the bare word when it can.
- A tagged string with a tag Relate has no type for (`md`) loses the tag and keeps its content, with a warning
  (`value.tag-dropped`); `--tags error` turns that into a failure.
- Typed values (dates, durations, points, uuids, vectors) are written with one of nine tags and keep their type.

**Rejected** (the second table): a range, a measurement, a nested map, an integer beyond 64 bits, a mixed array.
These are gram, and they have no Cypher type, so `check` stops them at the line with a remedy rather than storing
something approximate. `1e3` is not gram at all (it is a syntax error): write `1000.0`.

```bash
python value_types.py                 # needs: pip install ../../python
```

The full list of accepted and rejected constructs is [supported gram](../../docs/supported-gram.md).

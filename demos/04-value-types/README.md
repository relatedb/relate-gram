# The range of value types, and what is lost

Gram has more kinds of value than Cypher does, and a few ways to write the same value. `value_types.py` shows both
sides with the Python package.

**Accepted** (the first table): each kind of property loads as a Relate type, and export writes the value back.
Where the exported text differs from what you wrote, something was normalized:

- `0x1F` is the integer 31; the spelling is not kept.
- A string is written in double or single quotes, and export writes double quotes.
- A text tag (`md`, `html`, `css`, `svg`, `json`, `yaml`, `sql`, `cypher`, `gram`) says what the content is. The database
  has no place for it, so `load` keeps the content and warns (`value.tag-dropped`); `check` and `normalize` leave it be.
- Typed values (dates, durations, points, uuids, vectors) are written with one of nine tags and keep their type.

**Rejected** (the second table): a string without quotes (`Ada`, `` `Ada` ``), a tag that is not known, a range, a measurement, a nested map, an integer beyond 64 bits, a mixed array.
These are gram, and a data file does not take them, so `check` stops them at the line with a remedy rather than
storing something approximate. `1e3` is not gram at all (it is a syntax error): write `1000.0`.

```bash
python value_types.py                 # needs: pip install ../../python
```

The full list of accepted and rejected constructs is [supported gram](../../docs/supported-gram.md).

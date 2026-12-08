# Shallow JSON is gram

Gram's header record is written like a JSON object, and gram accepts quoted keys, so:

1. **Rename it.** `person.json` copied to `person.gram` is a gram file with a header record. relate-gram reads it and
   reports that a record's properties are not stored (`file.record-not-stored`); the record describes the file, not an
   element.
2. **Wrap it.** To make a *node* of a JSON object, put it inside parentheses with a label: `(:Person {...})`. For JSON Lines
   (one object per line), that is one `sed`: `sed 's/^/(:Person /; s/$/)/' people.jsonl`. Arrays of scalars become lists.
3. **Know where it stops.** What JSON has that Cypher does not is rejected at the line (a nested object is
   `value.map`; a number like `1e3` is a syntax error). `null` is the quiet one: gram has no null, so `null` reads as
   a bare word and loads as the string `"null"`. Nulls need handling before the conversion.

```bash
./run.sh      # needs the relate-gram command: cargo build --release
```

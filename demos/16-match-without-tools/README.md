# 16-match-without-tools

Problem demo for `match` ([RFC-010](../../design/rfc/RFC-010-match-elements.md), Finding Elements in Gram): finding nodes and relationships in a graph kept as text, with line tools.

This is the "without the tool" half; `match` is not implemented. It searches one graph, as written by hand, with one element per line, with one property per line, and as a layout directory. `expected.txt` records what works and what fails:

- With one element per line, `grep` returns whole elements, and a search by value can give a graph that stands on its own.
- It cannot tell an identifier from the same text in a string, or a label from a longer one without help.
- With one property per line, and so in a layout directory, it returns properties and no element.
- It returns relationships without their end nodes, which only `check --join` reports.
- It cannot follow a relationship to put conditions on both ends.
- A line copied from one form is not found in another that orders the properties differently.

`relate-gram` is used only to write the forms and to check what `grep` cut out.

```bash
demos/run.sh 16-match-without-tools
```

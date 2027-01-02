# Data model: The match command

## Pattern
- `nodes`: one or two node patterns (`labels`, typed `props`). A repeated variable makes one node used twice.
- `relationship` (optional): `type` (optional), typed `props`, `start`, `end` (indexes into `nodes`), `directed`.

## Graph (all searched inputs)
- **Element key**: an identifier, or for an anonymous element its file and position.
- **Node**: `definitions` (zero or more).
- **Relationship**: `definitions` (zero or more); with none, one `reference` giving its end nodes.
- **Definition**: input index, position (byte, line, column), labels or type, typed props, the element as the writer
  holds it (text values, comments), and for a relationship its `start` and `end` keys and the source chain it is in.

## Result
- The set of matched element keys, each marked **whole** when a node pattern or `--id` selected it; a node that is only
  an end is not. `--empty-ends` empties the others.

## Rules
- A definition satisfies a node pattern when it has every label and every property with an equal value.
- A node with no definition satisfies only a pattern with no label and no property.
- A matched element is written with all of its definitions.

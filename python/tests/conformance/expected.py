"""`expected.gram` (ADR-015 section 2.3; port of expected.rs).

An ordinary gram file under rules that make it read the same in every gram library. The runner
enforces them and fails the case on a breach:

- every node is defined once, at top level, with its labels and properties;
- a relationship is written singly, its end nodes named by identifier alone and defined earlier;
- no paths, forward references, annotations, header record or map values;
- an identifier is the element's `@id`, unless the case names an identity property for that kind,
  in which case it is only a handle and the property is written in the record.

Without spans, a repeated bare mention of a node is not a pattern (see gramread.py), so a node
defined twice is found by gram-frame's own `duplicate-definition` error only when the second
definition has content.
"""

from __future__ import annotations

from dataclasses import dataclass

import gram_value as gv

from .gramread import CaseFileError, Pat, Subject, parse_gram_with_header, props_dict
from .graph import Graph, node_line, relationship_line
from .value import expected_value


@dataclass
class Identity:
    """Which kinds of element take their identity from a named property (the case's settings)."""

    node_property: str | None = None
    relationship_property: str | None = None


def _props_of(s: Subject, id_property: str | None, as_id: bool) -> dict[str, gv.Value]:
    out = {}
    for k, v in props_dict(s.properties).items():
        try:
            out[k] = expected_value(v)
        except ValueError as e:
            raise CaseFileError(f"property `{k}`: {e}") from None
    if as_id and id_property is None and s.identity:
        out["@id"] = gv.string(s.identity).unwrap()
    return out


def _is_reference(p: Pat) -> bool:
    return not p.elements and bool(p.value.identity) and not p.value.labels and not p.value.properties.entries


def read_expected(text: str, identity: Identity | None = None) -> Graph:
    identity = identity or Identity()
    try:
        header, patterns = parse_gram_with_header(text)
    except CaseFileError as e:
        raise CaseFileError(f"expected.gram does not parse: {e}") from None
    if header is not None:
        raise CaseFileError("expected.gram has a header record; it holds only nodes and relationships")
    nodes: list[str] = []
    defined: dict[str, str] = {}
    relationships: list[str] = []
    for p in patterns:
        n = len(p.elements)
        if n == 0:
            s = p.value
            line = node_line(sorted(s.labels), _props_of(s, identity.node_property, True))
            if s.identity and s.identity in defined:
                raise CaseFileError(f"`{s.identity}` is defined more than once")
            if s.identity:
                defined[s.identity] = line
            nodes.append(line)
        elif n == 1:
            raise CaseFileError(
                "an annotation is not allowed in expected.gram (it reads as a one-element pattern)"
            )
        elif n == 2:
            a, b = p.elements
            for end in (a, b):
                if end.elements:
                    raise CaseFileError(
                        "a path is not allowed in expected.gram: write each relationship on its own"
                    )
                if not _is_reference(end):
                    raise CaseFileError(
                        "a relationship names its end nodes by identifier alone; "
                        "define the node at top level"
                    )
            if a.value.identity not in defined or b.value.identity not in defined:
                missing = a.value.identity if a.value.identity not in defined else b.value.identity
                raise CaseFileError(
                    f"the end `{missing}` is not defined before the relationship "
                    "(a forward reference, or not defined at top level)"
                )
            start, stop = defined[a.value.identity], defined[b.value.identity]
            labels = sorted(p.value.labels)
            if len(labels) != 1:
                raise CaseFileError(f"a relationship has exactly one type, found {labels}")
            relationships.append(
                relationship_line(
                    labels[0], _props_of(p.value, identity.relationship_property, True), start, stop
                )
            )
        else:
            raise CaseFileError(f"a pattern in expected.gram has at most two elements, found {n}")
    return Graph(nodes, relationships)

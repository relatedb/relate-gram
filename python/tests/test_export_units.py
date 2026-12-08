"""Unit tests of export.py: names, transaction handling, 16-bit vectors, normalize (ports the tests of src/names.rs)."""

from __future__ import annotations

import importlib.util

import pytest
import relate

from relate_gram import diagnostics as codes
from relate_gram.export import ExportFailure, export, identifier, name, normalize
from relate_gram.settings import ExportSettings


def test_identifier_integers_and_symbols():
    assert [identifier(t) for t in ("42", "0", "-7", "-0", "n0", "_x.y-z@w")] == ["42", "0", "-7", "-0", "n0", "_x.y-z@w"]
    assert identifier("007") == "`007`"
    assert identifier("-00") == "`-00`"


def test_identifier_quotes_what_a_symbol_cannot_hold():
    assert identifier("my id") == "`my id`"
    assert identifier("@x") == "`@x`"
    assert identifier("true") == "`true`" and identifier("false") == "`false`"
    assert identifier("") == "``"
    assert identifier("1a") == "`1a`"
    assert identifier("é") == "`é`"  # only ASCII letters make a symbol


def test_identifier_escapes():
    assert identifier("a`b") == "`a\\`b`"
    assert identifier("a\\b") == "`a\\\\b`"
    assert identifier("a\nb\rc\td") == "`a\\nb\\rc\\td`"
    assert identifier("a\x01b") == "`a\x01b`"
    assert identifier("//x") == "`\\/\\/x`"
    assert identifier(" /x/") == "` \\/x/`"


def test_name():
    assert name("Person") == "Person"
    assert name("my type") == "`my type`"
    assert name("@k") == "`@k`"
    assert name("true") == "true"


def _conn(*statements: str):
    conn = relate.connect(":memory:")
    cur = conn.cursor()
    for s in statements:
        cur.execute(s)
    return conn


def test_export_leaves_the_connection_as_it_was():
    conn = _conn("CREATE (:A {x: 1})")
    assert export(conn) == "(n0:A {x: 1})\n"
    assert conn.autocommit is True and not conn._transaction_open()
    conn.autocommit = False
    assert export(conn) == "(n0:A {x: 1})\n"
    assert conn.autocommit is False and not conn._transaction_open()


def test_open_transaction_is_refused_then_allowed_after_rollback():
    conn = _conn("CREATE (:A)")
    conn.autocommit = False
    conn.cursor().execute("RETURN 1")
    with pytest.raises(ExportFailure) as e:
        export(conn)
    assert [d.code for d in e.value.diagnostics] == [codes.EXPORT_IN_TRANSACTION]
    assert e.value.total == 1
    conn.rollback()
    assert export(conn) == "(n0:A)\n"


def test_config_errors():
    from relate_gram.settings import IdentityMode

    conn = _conn()
    for s in (ExportSettings(identity=IdentityMode.PROPERTY), ExportSettings(identity=IdentityMode.GENERATE, node_id_property="x")):
        with pytest.raises(ExportFailure) as e:
            export(conn, s)
        assert [d.code for d in e.value.diagnostics] == [codes.EXPORT_CONFIG]


def test_sixteen_bit_vectors_when_the_preview_is_open():
    try:
        conn = relate.connect(":memory:", preview="float16-coordinate-types")
        conn.cursor().execute("RETURN vector([1.0], 1, FLOAT16)")
    except Exception as e:  # noqa: BLE001
        pytest.skip(f"this relate-db has no 16-bit vectors: {e}")
    conn.cursor().execute("CREATE ({a: vector([1.0, -2.0], 2, FLOAT16), b: vector([1.0, -2.0], 2, BFLOAT16)})")
    text = export(conn)
    # an f16 and a bf16 payload of (1, -2), after the header the writer produces
    assert text.startswith("(n0 {a: embedding`") and ", b: embedding`" in text
    import base64, re

    def payload(tag: str) -> bytes:
        b64 = re.search(tag + r": embedding`([^`]*)`", text).group(1)
        return base64.b64decode(b64)[-4:]

    assert payload("a") == bytes([0x00, 0x3C, 0x00, 0xC0])
    assert payload("b") == bytes([0x80, 0x3F, 0x00, 0xC0])


def test_normalize():
    text = normalize("(a:Person {name: 'Ann'})-[:KNOWS]->(b)\n")
    assert text == "(a:Person {name: Ann})\n(b)\n\n(a)-[r0:KNOWS]->(b)\n"  # as `relate-gram normalize` prints it

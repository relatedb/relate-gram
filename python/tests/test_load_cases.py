"""`load` and `reject` cases of the conformance collection against `relate_gram.load.load` (spec 010, US3).

The runner under tests/conformance/ does the comparing: this file runs the load and reload cases, and
every reject case that does not depend on a position, calling the module directly (so it does not need
the package exports), and checks that a failed load leaves the database unchanged.
"""

from __future__ import annotations

import os

import pytest

from conformance import capabilities, collection, db, graph, suite
from conformance import load as load_runner
from conformance import reject as reject_runner
from conformance.case import Kind, read_case

import relate_gram as load_module  # the public API: load, LoadFailure


def _cases(kind: Kind):
    return [(i, d) for i, d in collection.cases(kind)]


def _applicable(case) -> bool:
    # The capabilities of this process's Relate and driver (16-bit vectors need the preview flag, which the process
    # sets before its first connection, and later Relate releases have none).
    return capabilities.applicable(case.requires, suite.probed_capabilities())


LOAD = _cases(Kind.LOAD)
REJECT = _cases(Kind.REJECT)


@pytest.mark.parametrize("case_id,path", LOAD, ids=[i for i, _ in LOAD])
def test_load_case(case_id, path):
    case = read_case(path, Kind.LOAD, case_id)
    if not _applicable(case):
        pytest.skip("the case needs a capability this Relate lacks")
    outcome = load_runner.run_load(case)
    assert outcome is None


@pytest.mark.parametrize("case_id,path", REJECT, ids=[i for i, _ in REJECT])
def test_reject_case_leaves_database_unchanged(case_id, path):
    case = read_case(path, Kind.REJECT, case_id)
    if not _applicable(case):
        pytest.skip("the case needs a capability this Relate lacks")
    # Here only the codes and the unchanged database count; positions are checked by test_check_reject_codes.
    d = case.dir
    text = (d / "input.txt").read_bytes() if (d / "input.txt").exists() else (d / "input.bin").read_bytes()
    sc = d / "start.cypher"
    start = sc.read_text(encoding="utf-8") if sc.exists() else collection.standard_start()
    conn = db.fresh(start)
    before = graph.dump_database(conn, False)
    if case.transaction:
        db.begin(conn)
    try:
        with pytest.raises(load_module.LoadFailure) as info:
            load_module.load(conn, text, reject_runner.settings.load_settings(case.settings))
    finally:
        if case.transaction:
            db.end(conn)
    expected = sorted(e.code for e in case.errors())
    got = sorted(d.code for d in info.value.diagnostics if d.is_error())
    assert got == expected
    assert graph.dump_database(conn, False) == before


def test_autocommit_restored_after_success_and_failure():
    conn = db.fresh("")
    assert conn.autocommit is True
    load_module.load(conn, b"(a:A)")
    assert conn.autocommit is True
    with pytest.raises(load_module.LoadFailure):
        load_module.load(conn, b"(a)-[r]-(b)")
    assert conn.autocommit is True
    conn.autocommit = False
    conn.rollback()
    # a fresh autocommit=False connection has no engine transaction yet: the load runs in its own
    load_module.load(conn, b"(b:B)")
    assert conn.autocommit is False
    assert not conn._transaction_open()


def test_in_transaction_refused():
    conn = db.fresh("")
    db.begin(conn)
    try:
        with pytest.raises(load_module.LoadFailure) as info:
            load_module.load(conn, b"(a:A)")
    finally:
        db.end(conn)
    assert [d.code for d in info.value.diagnostics] == ["load.in-transaction"]

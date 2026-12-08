"""A database for a case: in memory, built from `start.cypher` (ADR-015 section 2.2; port of db.rs)."""

from __future__ import annotations

from typing import Any

import relate


def query(conn, q: str, params: dict[str, Any] | None = None) -> list[list[Any]]:
    """Run a statement and return its rows as lists of values."""
    cur = conn.cursor()
    if params:
        cur.execute(q, params)
    else:
        cur.execute(q)
    try:
        return [list(r.values()) for r in cur.fetchall()]
    except relate.Error:
        return []


def begin(conn) -> None:
    """Open an explicit transaction on a DB-API connection (autocommit off, one statement run)."""
    conn.autocommit = False
    query(conn, "RETURN 1")


def end(conn) -> None:
    """Roll back whatever transaction is open and return to autocommit."""
    try:
        conn.rollback()
    finally:
        conn.autocommit = True


def apply_start(conn, text: str) -> None:
    """Run statements, each ending in a semicolon at the end of a line, in file order."""
    statement = ""
    for line in text.splitlines():
        if not line.strip() and not statement:
            continue
        statement += line + "\n"
        if line.rstrip().endswith(";"):
            q = statement.strip().rstrip(";")
            try:
                query(conn, q)
            except Exception as e:
                raise RuntimeError(f"start.cypher: `{q}`: {e}") from None
            statement = ""
    if statement.strip():
        raise RuntimeError(f"start.cypher: a statement does not end in `;`: {statement.strip()}")


def fresh(start: str = ""):
    """A fresh in-memory connection with the starting statements applied."""
    conn = relate.connect(":memory:")
    apply_start(conn, start)
    return conn

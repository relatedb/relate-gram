// A database for a case: in memory, built from `start.cypher` (ADR-015 section 2.2; port of db.rs).
import { Database, type Connection, type ParamValue } from "@relate/relate";

/** Run a statement and return its rows as arrays of values, in column order. */
export function query(conn: Connection, q: string, params?: Record<string, ParamValue>): unknown[][] {
  const r = params ? conn.query(q, params) : conn.query(q);
  return r.rows.map((row) => r.columns.map((c) => row[c]));
}

/** Open an explicit transaction. */
export function begin(conn: Connection): void {
  conn.begin();
}

/** Roll back whatever transaction is open. */
export function end(conn: Connection): void {
  conn.rollback();
}

/** Run statements, each ending in a semicolon at the end of a line, in file order. */
export function applyStart(conn: Connection, text: string): void {
  let statement = "";
  for (const line of text.split(/\r?\n/)) {
    if (line.trim() === "" && statement === "") continue;
    statement += line + "\n";
    if (line.trimEnd().endsWith(";")) {
      const q = statement.trim().replace(/;+$/, "");
      try {
        query(conn, q);
      } catch (e) {
        throw new Error(`start.cypher: \`${q}\`: ${e instanceof Error ? e.message : String(e)}`);
      }
      statement = "";
    }
  }
  if (statement.trim() !== "") throw new Error(`start.cypher: a statement does not end in \`;\`: ${statement.trim()}`);
}

/** A fresh in-memory connection with the starting statements applied. */
export function fresh(start = ""): Connection {
  const conn = Database.open(":memory:").connect();
  applyStart(conn, start);
  return conn;
}

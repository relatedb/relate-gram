# The conformance collection

Cases that state what relate-gram accepts, rejects, loads, exports, normalizes and fixes, written so that an
implementation in another language can run the same files. The decision is ADR-015 (design/adr);
this file is the guide to the files. Version: `VERSION`. The grammar the cases were written against:
`GRAMMAR_VERSION`.

## Case form

A case is a directory `conformance/<kind>/<id>/`. The kinds:

| Kind | Files | Runs |
|---|---|---|
| `reject` | `case.gram`, `input.txt` or `input.bin`, optional `start.cypher` | `check` and `load` |
| `load` | `case.gram`, `input.txt`, `expected.gram`, optional `start.cypher`, optional `exported.txt` | `load`, and `export` with `exported.txt` |
| `export` | `case.gram`, `start.cypher`, `exported.txt` or `Error` nodes | `export` |
| `fix` | `case.gram`, `input.txt`, `fixed.txt` | `fix` |
| `normalize` | `case.gram`, `input.txt` or `input-1.txt` and up to two more, `normalized.txt` or `Error` nodes | `normalize` (ADR-025 section 2.4), with no database; several inputs are written as one; settings `format`, `stripComments`, `extensions`. A command of the Rust crate; the packages declare the capability `normalize` unsupported |
| `identify` | `case.gram`, `input.txt`, `identified.txt` or `Error` nodes, optional `mapping.txt` | `identify` on one file |
| `sum`, `merge`, `part` | `case.gram`, `input-1.txt` and up to two more, `composed.txt` or `Error` nodes | the command of ADR-024 on the inputs; `part` reads several as one directory and `composed.txt` holds each file under a `== name` line; setting `files` |

`case.gram` has a header record with `requires` (capabilities), optional `settings` (lowerCamelCase
keys) and optional `transaction: true`, then expectation nodes: `Error`, `Warning`, `Counts`,
`Applied`, `Remaining`. `input.txt`, `input.bin`, `exported.txt`, `normalized.txt` and `fixed.txt` are byte strings, never
parsed; `.gitattributes` keeps a checkout from changing their line endings. `expected.gram` is the graph
after a load: nodes defined once at the top level, single-hop relationships whose ends are named by an
identifier and defined earlier. A `reject` case without `start.cypher` uses `conformance/start.cypher`.

Relate releases differ in what they store (1.6 has no 16-bit vectors, refuses lists of points in different coordinate systems or of mixed temporal kinds, and returns dates before year 1), so such cases require a capability (`vector-16-bit`, `mixed-point-lists`, `mixed-temporal-lists`, `date-before-year-1`) that the probe of the runner decides, and a runner on a Relate without the preview flag runs the flag-set pass without it.

Details beyond ADR-015, found while converting the Rust tests:

- A `reject` case whose errors include a `match.*` code, or that requires `!vector-16-bit`, is not
  checked without a database, because `check` cannot report those.
- Cypher in `start.cypher` has no `\r`, `\b` or `\f` string escapes (Relate keeps the backslash); use
  `\u000D`, `\u0008` and `\u000c`.
- Annotation cases carry the marker text, message included, in `fixed.txt`.
- The `format` setting of an `export` case (`multiline` or `lines`, ADR-021 section 2.6) and of a `normalize` case need the capability `multiline-form`, which an implementation declares until it offers the multiline writer. The Python and TypeScript packages declare it unsupported, so their runners skip these cases by name.
- The `extensions` setting (ADR-019 section 2.1) is one string of extension names separated by commas,
  for a load or an export; a case that sets it requires the capability named for the extension
  (`annotations`), which an implementation declares until it offers the extension. In a `load` case the
  `exported.txt` export and its reload use the same extensions. `Counts` takes `annotationsOnNodes` and
  `annotationsOnRelationships`.

## Comparing graphs and values

Both sides of a graph comparison reduce each property value to a gram-value `Value` and compare their standard
spellings as multisets, ignoring generated identifiers. The database side reads a property with
`valueType()` and `toString()` (neither side uses the exporter):

|---|---|---|
| integer `5`, `-0` | `INTEGER` | `5`, `0` |
| float `1.5`, `1.0`, `-0.0`, `1.0e21` | `FLOAT` | `1.5`, `1.0`, `-0.0`, `1000000000000000000000.0` |
| boolean | `BOOLEAN` | `true` |
| string | `STRING` | the string itself (not quoted) |
| list | `LIST<T NOT NULL>` (`LIST<NOTHING>` for `[]`); `[1, 2.5]` is stored as `LIST<FLOAT>` | `[a, b]`, elements unquoted, so a list is read with `[x IN n.k \| toString(x)]` |
| date | `DATE` | `2024-01-15` |
| time | `ZONED TIME` | `10:30:00+01:00`, `10:30:00Z` |
| local time | `LOCAL TIME` | `10:30:00.5` |
| datetime | `ZONED DATETIME` | `2024-01-15T10:30:00+01:00[Europe/Paris]` |
| local datetime | `LOCAL DATETIME` | `2024-01-15T10:30:00` |
| duration | `DURATION` | `P1Y2M3DT4H5M6.789S` |
| point | `POINT` | `point({x: 1.5, y: 2.0, crs: 'wgs-84'})`: a crs name, not an SRID, so a point is read with `.srid`, `.x`, `.y`, `.z` |
| UUID (`uuid('...')`) | `UUID` | lower-case `8-4-4-4-12` |
| vector | `VECTOR<K NOT NULL>(n)` with `K` one of `FLOAT32`, `FLOAT` (for FLOAT64), `INTEGER8` and the other integer kinds, `FLOAT16`, `BFLOAT16` | `vector([1.0, 2.5], 2, FLOAT32)`; `FLOAT` is written for 64-bit |

On the expected side an integer, decimal, boolean, string or bare symbol, an array, and a tagged string
(the tag's normal content, so `10:30Z` and `10:30:00Z` meet) map to the same values.

## Types an expected graph can hold, and the case that holds each

| Type | Case |
|---|---|
| integer, float, boolean, string, list, empty list | `load/values`, `load/empty-array` |
| date, time, local time, datetime, local datetime, duration | `load/typed-*` |
| point (2D, 3D, lists of points) | `load/typed-point`, `load/typed-lists` |
| UUID | `load/typed-uuid` |
| vectors (float32, float64; 16-bit with the flag) | `load/embedding-*`, `load/embedding16-*` |

Integer vectors cannot be written in gram; `export/value-integer-vector` covers them.

## Vocabulary and capabilities

`vocabulary.gram` lists the labels and capability names a case may use; the collection checks fail on
any other. `capabilities.gram` gives the probe for each capability: a Cypher statement that must
succeed, an explicit transaction, a property of the runner's gram reader (the Rust runner reads gram through `gram-frame`), or an operation the
implementation declares. A requirement may be negated with `!`. The 16-bit probe depends on Relate's
process-wide `RELATE_PREVIEW=float16-coordinate-types`, so a run has two passes. A declared file,
`declared-capabilities.gram`, may only remove a capability: `(:Capability {name, supported: false,
reason})`. `known-failures.gram` lists `(:KnownFailure {case, reason, issue})`; such a case must still
fail, and an unexpected pass fails the run.

## Running

```bash
cargo test --test conformance      # flag unset; writes target/conformance/flag-unset.gram
cargo test --test conformance16    # flag set; writes target/conformance/flag-set.gram
CONFORMANCE_REQUIRE_LINT=1 cargo test --test conformance_checks
```

Each results file has one `(:Result {case, status, version})` per case; `status` is `passed`,
`failed`, `skipped` or `not-applicable`. Together the two files cover every case. The checks need the
`gram` tool for the lint step (`cargo install gram-data --locked --version 0.9.0`) and the `gram-frame`
tool for a second strict check of the same files (`cargo install gram-frame-cli --locked --version 0.1.11`);
without a tool its step is skipped unless `CONFORMANCE_REQUIRE_LINT=1`.

## Tests that stay in Rust

- Message contents, the related positions of a diagnostic, the order in which elements are created, and
  the library's internals and public types.
- Fixer rounds and annotation counters, descriptions, refusal of a fix that makes things worse, and
  the check that a fixed file loads (`tests/fix.rs`). Idempotence of every `fix` case runs in
  `tests/conformance.rs`.
- Export states Cypher cannot create (NaN, infinities, NUL, empty key), idempotence, no modification of
  the database, the transaction state after a refusal, and the dtype and integer-vector messages
  (`tests/contract/export_*.rs`, `export_embedding.rs`).
- The float bit-for-bit round trip, the limit messages, the cap on reported errors beyond its `total`,
  settings variants, and duplicate stored identifiers the file does not touch (`tests/contract/`).
- The 16-bit tests that assert message text (`tests/embedding16*.rs`), the command-line tests, the
  renderer, property tests, performance, and `tests/corpus.rs`.

## Codes without a case

Each diagnostic code of the library has a case, except these, each with its reason:

- `construct.unsupported`: a guard against a grammar upgrade; no input of the pinned grammar reaches it, and a tree-sitter node cannot be built by hand.
- `extension.unknown`: raised where a caller names the extensions (the command line, the settings of a case), never by a file, so a case file cannot reach it; `tests/cli.rs` and the settings unit test cover it.
- `load.database-error`: a failure of the database itself while writing; no input makes Relate fail that way.
- `id.undefined-reference`: reported only by the strict check over several inputs (ADR-020), which has no single-file case form in this collection; `tests/strict.rs` and `tests/cli_strict.rs` cover it. A multi-input case kind would amend ADR-015 and comes with the Python and TypeScript follow-up.
- `format.drift`: reported only by `check --format multiline` (ADR-021 section 2.5), which a reject case does not run; the text that clears it is the `normalize` cases `format-*`, and the unit and command tests are in `tests/canonical.rs`.
- `layout.root`: the root file of a layout directory is malformed. Reported only by `check` on a layout directory (ADR-022 section 2.6, ADR-023 section 2.7), which needs a directory of files and has no case form in this collection, for the reason above; `tests/layout.rs` covers it.
- `layout.file-name`: a file of a layout directory has a name no partition has. Reported only by `check` on a layout directory (ADR-022 section 2.6, ADR-023 section 2.7), which needs a directory of files and has no case form in this collection, for the reason above; `tests/layout.rs` covers it.
- `layout.misplaced`: an element is in a partition file other than the one its partition key selects. Reported only by `check` on a layout directory (ADR-022 section 2.6, ADR-023 section 2.7), which needs a directory of files and has no case form in this collection, for the reason above; `tests/layout.rs` covers it.
- `id.tilde-in-node`: a node identifier contains `~`. Reported only by `check` on a layout directory (ADR-022 section 2.6, ADR-023 section 2.7), which needs a directory of files and has no case form in this collection, for the reason above; `tests/layout.rs` covers it.
- `identify.input`: reported by `identify` for a layout directory (a partition file that holds a record, a set of inputs that is not one file or one directory) and for a missing writer prefix, none of which has a case form here (an `identify` case is one file with a prefix); `tests/identify.rs` covers it. The settings of an `identify` case are `prefix` (default `w4k2m7qxa3c`), `start` (default 1), `generate` (`prefix-counter` or `property:NAME`) and `all`; the capability `identify` is declared, and the Python and TypeScript packages declare it unsupported until their ports (ADR-023 section 2.9, spec 017).
- `id.relationship-shape`: a relationship identifier is not its start node's identifier, `~` and a suffix. Reported only by `check` on a layout directory (ADR-022 section 2.6, ADR-023 section 2.7), which needs a directory of files and has no case form in this collection, for the reason above; `tests/layout.rs` covers it.
- `id.source-mismatch`: a relationship identifier's source part is not its start node. Reported only by `check` on a layout directory (ADR-022 section 2.6, ADR-023 section 2.7), which needs a directory of files and has no case form in this collection, for the reason above; `tests/layout.rs` covers it.
- `id.prefix-shape`: a minted-form identifier has a malformed root prefix. Reported only by `check` on a layout directory (ADR-022 section 2.6, ADR-023 section 2.7), which needs a directory of files and has no case form in this collection, for the reason above; `tests/layout.rs` covers it.
- `match.pattern`: reported only for the pattern text of `match` (ADR-026 section 2.2), which is not a file of this collection; `tests/matching.rs` covers it.
- `id.missing`: reported only by the strict check with `--require-ids` (ADR-020); covered by `tests/strict.rs` and `tests/cli_strict.rs`, for the reason above.

## Partition vectors

`layout-vectors.txt` carries the identifier-to-partition rule of ADR-022 section 2.3 for 1, 256 and 4,096 files: one line per partition key, tab-separated (the key, then its partition at each count), computed with an independent SHA-256 (Python `hashlib`). `tests/layout.rs` checks the Rust implementation against it, and the Python and TypeScript ports must read the same file when they implement the layout, since a mistake in one port would move elements between files.

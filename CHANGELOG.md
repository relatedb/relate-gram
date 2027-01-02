# Changelog

All notable changes to relate-gram are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project follows
[Semantic Versioning](https://semver.org/spec/v2.0.0.html); until 1.0, a minor version may change the
command line or the library interface.

## [Unreleased]

### Added: `match` (ADR-026)

- `relate-gram match PATTERN INPUT...` finds nodes and relationships in gram files and directories, without a database, and prints them as gram. A pattern is gram: one node, or one relationship with its two ends, matched as Cypher's `MATCH` would.
- `-e`, `-f` and `--id` select more; `--empty-ends` writes end nodes with no content; `-n`, `-c`, `-l` and `-q` answer where, how many, which files, or only with the exit status.
- A file with a duplicated or undefined element is searched and the problem reported. The command is in the Rust crate only.

### Upgrading: exit status (ADR-009)

A script that tests for exit status 1 from these commands has to test for 2.

- **One rule for every command.** 0 is success and the answer yes, 1 means the command ran and the answer is no, and 2 means it could not do what was asked.
- **`load`, `normalize`, `export`, `sum`, `merge` and `part`** now exit with 2, not 1, when they refuse their input or cannot write what a database holds.
- **Unchanged:** `check` exits with 1 when it finds errors, `fix` with 1 when errors remain, and `identify` with 2 when it refuses.

### Upgrading: gram profiles (ADR-025)

Some files and scripts that worked before are now refused.

- **Quote your strings.** A bare word (`name: Ada`) and a backticked or fenced string without a tag are errors. Run `relate-gram normalize FILE -o FILE` once on each file; it rewrites those strings and nothing else.
- **Layout directories written by an earlier build** have `kind` and `partition` without quotes in `root.gram`, and may have bare values in the partition files. Run `relate-gram fix --in-place --no-annotate` on each file of the directory. On `root.gram` it corrects the strings and then reports `file.kind`, which is expected for a root file on its own.
- **Unknown tags are errors** (`value.tag-unknown`). The `--tags` option and the `tags` setting are gone. Text tags (`md`, `html`, `css`, `svg`, `json`, `yaml`, `sql`, `cypher`, `gram`) are data.
- **`normalize` no longer loads and exports.** It keeps your file as written except for the strings. For the old output use `load` and `export`. `--identity`, `--node-id-property` and `--relationship-id-property` are removed from it; use `identify`.
- **`fix` no longer takes `--format`.** Use `normalize --format`.
- **Exported text** now has every plain string in double quotes, so a diff against an earlier export changes those lines.
- **Library:** `LoadSettings.tags`, `TagPolicy`, `FixOptions.format` and `canonical::normalize` are removed; `relate_gram::normalize` is new.
- **Python and TypeScript:** `normalize` is removed from both packages. It is a command of the Rust crate.

### Changed: gram profiles (ADR-025)

- A data string is double-quoted, single-quoted or tagged (`value.string-unquoted`, `value.string-backticked`).
- The known tags are the nine value tags and nine text tags; `value.tag-unknown` replaces dropping an unknown tag. `value.tag` is removed. `check` is silent about text tags; `load` still warns `value.tag-dropped` for them.
- `normalize` accepts any valid gram, takes several inputs, works without a database and has `--strip-comments`.
- `fix` corrects the quoting of strings.
- Writers emit plain strings double-quoted. Text tags are kept by the text commands and do not make values differ.

### Fixed

- Comments are kept by the multiline form, the stream (`--lines`), `sum`, `merge`, `part` and `identify` (ADR-021 section 2.7). They were dropped.
- A file with a syntax error is reported even when `max_diagnostics` is 0 (it was dropped, and the command or call succeeded).
- `merge`, `sum` and the multiline form no longer read a `{` inside a comment as a node's record.
- A relationship identifier holding a backtick is found when another file defines it.
- A layout's `root.gram` must be of kind `composite-property-graph`.

### Added

- `relate-gram COMMAND --help` (and `relate-gram help COMMAND`) shows that command's usage, options and an example. `--version` no longer prints the general help after the version.
- `relate-gram sum`, `merge` and `part` (ADR-024, spec 018): combine graphs keeping every element or one element per identifier, and write one graph as a layout directory, all without a database. New diagnostic codes `header.type-conflict`, `header.reserved-key` and `id.counter-without-base`; conformance case kinds and capabilities `sum`, `merge` and `part`. Library: `relate_gram::compose`, `has_record` and `joined_text`.
- `sum`, `merge` and `part` in the Python and TypeScript packages (spec 019), as functions over text that read and write no files; they pass the same conformance cases.
- `file.duplicate-record` (ADR-020 section 8): a graph read from several files has one header record. The message prints the commands that repair it. A record in a file after the first of a directory now loads; before, it was a syntax error.
- `--format NAME` on `export`, `normalize`, `check` and `fix` names the text format: `multiline` (one property per line, identifier order; ADR-021) or `lines` (one element per line); `--lines` is short for `--format lines`. `check` and `fix` accept both, and a file that differs is reported as `format.drift`. Library: `TextFormat`, `check_format`, `FixOptions.format`.
- `relate-gram identify` (ADR-023 section 2.9, spec 017): names the elements of a gram file or layout directory that have no identifier, keeps every other identifier, and writes the multiline form. `--all` renames every element (`--mapping FILE` records `old<TAB>new`), `--generate prefix-counter|property:NAME`, `--prefix`, `--start`, `--delegate`, `-o`, `--json`. The writer prefix and counter are kept in the writer's own state file (`relate-gram/writer` in the configuration directory), never in a gram file. New diagnostic codes `identify.property-missing`, `identify.property-unusable`, `identify.property-duplicate`, `identify.reissue` and `identify.input`.
- The conformance case kind `identify` and the capability `identify` (declared; the Python and TypeScript packages declare it unsupported until their ports); the demo `demos/11-identify`; `IDENTIFY=1 scripts/merge-scenarios/writers.sh`.
- Library: `relate_gram::identify` and `relate_gram::writer`.

### Changed

- Reads gram with `gram-frame` 0.1.11 (`tree-sitter-gram` 0.9.0), and takes comment locations from it. Some text that loaded before is now a syntax error: anything between a tag and its string (``md `x` ``), a space between a fence and its tag (```` ``` md ````), a comment on a fence's opening line, and `/**/`.
- A layout `root.gram` with a syntax error after its record is reported; before, `check` and the composition operations accepted it.
- A layout directory whose `root.gram` has a key with a value outside the value rules, such as a nested map, is refused; before, `check` and `load` accepted it with a warning.
- `check --join` and `check DIR` refuse a second header record, which they accepted before although `load` failed on it.
- `export --dir` names `--identity property --node-id-property NAME` and `identify` in its error for elements that have no identifier.
- New dependency `getrandom` (the writer prefix is drawn from the operating system's random source).

### Internal

- The `release` workflow now publishes the crate to crates.io as its last job, after the GitHub release; the separate `publish` workflow is gone.

## [0.5.0] - 2026-12-18

Relate 1.7, and the first extension. A minor version: the crate needs Relate 1.7 and Rust 1.99, the settings
structs gain a field, and 16-bit embeddings no longer load.

### Added

- The opt-in `annotations` extension (ADR-019, RFC-008; experimental): `relate-gram check|load|export|normalize --extension annotations`, or `extensions` on `LoadSettings` and `ExportSettings`. An annotation (`@k(1) (n)`, `[id:Label {k: 1} | (n)]`) loads as one relationship typed `@<label>`: a self-loop on a node, a parallel relationship carrying the reserved key `@of` on a relationship. An annotation with no identifier is matched on reload by its target and type. Export writes annotations last and checks every `@of` link. New diagnostic codes `extension.unknown`, `annotation.labels`, `annotation.nested`, `annotation.target`, `annotation.anonymous-target`, `annotation.missing-target`, `annotation.invalid` and `annotation.duplicate`; the load report counts annotations. Without the extension an annotation is still an error, now naming the extension.

### Changed

- Requires Relate `~1.7` (was `~1.0`) and Rust 1.99 (the toolchain pin and `rust-version` follow Relate's own). The library follows Relate 1.7's `Value::Map` (`ValueMap`) and packed `Value::Vector` coordinates; load and export results are unchanged.
- `F16` and `BF16` embeddings do not load: Relate 1.7 no longer supports the FLOAT16 and BFLOAT16 vector kinds, so the preview flag `float16-coordinate-types` is gone. The load stops before writing, with one `value.tag-content` error per value that says so. `F32` and `F64` are unchanged.
- `RELEASING.md`, `README.md` and `docs/supported-gram.md` describe Relate 1.7.
- A pattern nested more than 256 levels deep is an error (`construct.unsupported`). The limit is gram-frame's (its ADR-010): patterns compose by reference, so deep nesting is not idiomatic, and it is hard on WebAssembly hosts. The profile reports the refusal; the limit can be raised in gram-frame if a real need appears.

### Conformance

- Collection 0.2.0 adds the `annotations` capability and the setting `extensions`; the load report counts `annotationsOnNodes` and `annotationsOnRelationships`. Generated annotation names (`a0`, `a1`, ...) count as generated identifiers when graphs are compared.
- Collection 0.1.1: Relate 1.6 stores no mixed lists, no 16-bit vectors and returns dates before year 1, so the cases that depend on those are gated by new capabilities (`mixed-point-lists`, `mixed-temporal-lists`, `date-before-year-1`): `load/typed-lists` and `export/typed-lists` keep one coordinate system per list, and `load/typed-lists-mixed-points`, `export/typed-lists-mixed-points` and `load/typed-date-before-year-1` carry the rest. No library change.

### Internal

- `gram-frame` is pinned `=0.1.9` (ADR-016 2.4); the suite and the conformance collection pass unchanged.


## [0.4.0] - 2026-12-03

Gram is read through `gram-frame`. A minor version: the library's parser modules are gone, and one input that
loaded with a warning is now an error. Everything else a file can say is read as before.

### Changed

- The loader, `check` and the fixer read gram through `gram-frame` (ADR-016), pinned `=0.1.6`, instead of the
  crate's own syntax, value and plan layers over `tree-sitter`. Accepted input, diagnostic codes, messages,
  positions and exported text are unchanged across the 214 conformance cases and the test suite.
- A tagged string whose tag the reader cannot lower at all (a tag spelled `true`, for example) is a
  `construct.unsupported` error at the value; it used to load with the tag dropped and a warning.
- The fixer never places its `// relate-gram:` comment line inside a multi-line string, including a string in an
  element that `gram-frame` drops (a duplicate key, an invalid value, a second definition, a containment cycle). It
  removes a tag on an array element exactly, keeping a comment or a space beside it.
- Node order and the position of a relationship-kind conflict follow the first appearance and the end written,
  also for a left arrow and a quoted identifier.

### Removed

- Library users: the public modules `syntax`, `values` and `plan` are removed. `check`, `load`, `export`, `fix`,
  `diagnostics`, `settings`, `names`, `render` and `typed` remain.

### Internal

- `tree-sitter` and `tree-sitter-gram` are test-only dependencies (the corpus and a grammar node-kind guard); the
  C grammar is still compiled for `gram-frame`, so a C compiler is still needed to build. `relateby-gram` and
  `relateby-pattern` are no longer dependencies: the conformance runner reads its case files through
  `gram-frame` too.

## [0.3.0] - 2026-11-15

Vectors: the `embedding` tag carries Relate's float vectors through gram. A minor version: a tag that used to be
dropped is now stored, and exports that failed for vectors now succeed.

### Added

- The `embedding` tag (ADR-014, `gram-value` 0.2): a Relate vector of `FLOAT32` or `FLOAT64` is written as an
  `embedding` tagged string on export and loaded back as the same vector; the 16-bit kinds (`F16`, `BF16`) load only
  in a process started with `RELATE_PREVIEW=float16-coordinate-types` and otherwise stop the load before any write,
  with an error at each such value. `check` finds, without a database, a dimension above 4096 (Relate's limit), a
  NaN or infinite element, and an array of embeddings. Integer vectors still cannot be exported, and the error now
  says that `embedding` carries float vectors only.
- A warning, `value.decimal-precision`, with the position of a decimal that a 64-bit float cannot hold exactly
  (`0.1000000000000000055511151231257827`). It still loads as the nearest float; decimals a float holds exactly
  (`0.1`, `1.50`) give no warning, and nothing is rejected that loaded before.

### Changed

- A file that used `embedding` as an unrecognized tag used to load the value as a string with a `value.tag-dropped`
  warning; it is now recognized, so the value is a vector or a located error.
- Library users: `typed::Tag` has a ninth variant, `Embedding`; exhaustive matches need an arm. `gram-value` is 0.2.

## [0.2.0] - 2026-11-15

Typed tags, and `gram-value` as the value model. A breaking minor version for library users and a visible
change for exported strings; see Changed.

### Added

- Typed tags (ADR-011): a tagged string with the tag `date`, `time`, `localtime`, `datetime`,
  `localdatetime`, `duration`, `point` or `uuid` loads as a value of the matching Relate type, an array of one
  such tag loads as a list of that type, and typed values export as tagged strings, so a database holding them
  can be exported and read back with equal values. The content forms are in `docs/supported-gram.md`. Their validation comes from the
  `gram-value` crate (ADR-012), narrowed by a Relate profile: a time or datetime needs an offset, and a point needs
  an SRID of 4326, 7203, 4979 or 9157. Seconds are optional. A point is written ``point`SRID=4326;12.5 55.7` ``
  (three numbers for 4979 and 9157), the form other gram tools use.
- The diagnostic code `value.tag-content`: the content of a recognized tag does not follow its form. `check`
  finds it without a database, except whether a zone name exists and matches its offset, which only a load can
  tell.
- Library: the new `typed` module holds the tags and the profile; the crate now depends on `gram-value` 0.1
  (ADR-012). Property values are held as `gram_value::Value` (ADR-013, below).

### Changed

- Property values are held and written through `gram-value` (ADR-013). A string property that is a symbol is
  now exported bare (`status: active`, not `status: "active"`); any other string stays double-quoted, and a
  leading `/` in a string value is no longer escaped. Integers, floats, booleans, lists, points and the other typed
  values are written as before. Library items removed or changed against 0.1.0: `values::PropValue` is replaced
  by `values::Lowered` (a `gram_value::Value` with positions), `plan::PlannedNode.props`,
  `plan::PlannedRel.props` and `plan::value_text` use it, and `names::string_literal` is removed.
- A file that wrote one of those eight tags on a string used to load the content as a string with a warning. It
  now loads a typed value, or fails with `value.tag-content` if the content does not follow the form. To keep a
  plain string, remove the tag or use another one. The tree-sitter-gram corpus itself writes ``time`17:35` `` and
  ``point`30 10` ``; neither is accepted (a time needs an offset, a point needs an SRID), but ``time`17:35Z` `` loads.
  Extended well-known text (``point`SRID=4326;POINT(1 2)` ``) is not accepted either; write ``point`SRID=4326;1 2` ``.
- Vectors still cannot be exported; the error now names the vector.

### Known limits

- `week` and `weekDate`, which `gram-value` knows, are not recognized: they are dropped like any other unrecognized
  tag, because Relate has no type for them.
- A UUID loaded into a persisted database reads back as a string after the database is reopened, because this
  crate builds Relate without its default `parquet` snapshot codec (SPIKE-005 notes). Dates, times, datetimes,
  durations and points survive a reopen.

- Built against tree-sitter-gram 0.7.0. An empty array (`{tags: []}`) now parses: it loads as an empty list
  and an empty list exports as `[]` (it used to be a syntax error and an export error). A measurement with a
  decimal magnitude (`3.5kg`) parses and is rejected as a measurement, like `168cm`.

## [0.1.0] - 2026-11-13

First release: gram support for Relate, phase 1 (one graph space; see `design/rfc/RFC-003-*.md` for the
later phases).

### Added

- **Load** gram text into a Relate database in one transaction (`relate_gram::load`): nodes, relationships,
  paths and the top-level record, with a strict subset that rejects anything that does not map directly to
  Cypher. Identifiers are stored as `@id`, and loading an edited file into the same database matches
  elements instead of duplicating them. An identity property can be used instead of `@id`.
- **Export** a Relate database as gram (`relate_gram::export`), deterministically, with `auto`, `generate`
  and `property` identifier modes. A value with no gram form is an error that lists every offender.
- **Errors with positions.** Every error and warning has a stable code, a line, column and byte offset, and a
  message, and is rendered with the source line and a marker (`relate_gram::render`).
- **`relate-gram` command**: `check`, `load`, `export`, `normalize` and `fix`.
- **`relate-gram fix`** corrects the errors that have a mechanical correction (missing relationship types,
  undirected and bidirectional arrows, fat and wavy arrows, `::`, octal literals, mixed number arrays, tags),
  writes a new file by default, and marks the errors it cannot fix with `// relate-gram:` comments.
- Documentation: a five-minute quickstart (`docs/quickstart.md`) and a list of what is supported and why
  (`docs/supported-gram.md`).

### Known limits

- Concurrent writers, WebAssembly, and Windows are not tested. Loading is tested up to 50,000 elements.
- Relationships and nodes written without an identifier are created again on every load.
- Ranges, measurements, nested maps, annotations, subject patterns and tags with a meaning (dates, points)
  are not supported; named graphs are planned.
- Built and tested against Relate 1.0.1 (requirement `~1.0`).

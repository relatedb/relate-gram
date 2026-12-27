# Research: the `identify` command

Questions the spec left to the plan, and what the code already offers.

## D1. Where the random prefix comes from

- **Decision**: the `getrandom` crate, version 0.3, as a direct dependency. A root prefix draws 50 bits and maps them to `a-z2-7`; the draw is rejection-free (5 bits per character).
- **Rationale**: the spec asks for the operating system's source and for no new dependency if one already gives it. `getrandom` 0.2 and 0.3 are in `Cargo.lock` through Relate's tree, so no new code is compiled; naming it directly makes the use explicit and testable (SC-005).
- **Alternatives**: reading `/dev/urandom` (Unix only); seeding from `std::collections::hash_map::RandomState` (per-thread keys, incremented per instance, which couples successive draws); a time-based seed (predictable, collides for jobs started together).

## D2. The state file

- **Decision**: `relate-gram/writer` under `$XDG_CONFIG_HOME`, else `$HOME/.config`, else `%APPDATA%`; if none is set, an error that names `--prefix`. Lines: the prefix, the next counter, then one line `<prefix> <next delegation number>` per prefix that delegated. Written through a temporary file and a rename; an exclusive lock file `writer.lock` beside it is taken for the run.
- **Rationale**: matches the resolution order of the spec; plain text a person can read and delete. The lock keeps two runs of one writer from taking the same range.
- **Alternatives**: a state file in the repository (rejected by ADR-023 2.3: the counter stays outside the files); the directory's `.relate.writer` (a file Relate keeps beside a graph for its own purposes; relate-gram does not write it).
- **Open to the user**: none; the layout of the delegation lines is internal and can change before release.

## D3. What the canonical model already provides

`canonical::from_source` returns a `Document` of `Unit::Node` and `Unit::Chain` with `Option<String>` identifiers and `End::Id` or `End::Anon`; `canonical::write` orders and prints it. Reading and writing need no new code. What is new is the pass between them (`identify.rs`) and the grouping of units into partition files, for which `layout::partition_of_identifier` and `layout::file_name` exist.

## D4. Anonymous elements inside paths

`(a)-[:R]->()-[:S]->(b)` has an anonymous node shared by two hops, which is why a chain with more than one hop exists in the model. Naming it needs a statement of its own; decision 2 of the plan splits the chain. The labels and properties of an anonymous end move to that statement unchanged.

## D5. Backward hops

A hop written `<-[:R]-` keeps its arrow in the canonical form but stores the relationship from the other end. `identify` takes the source from the stored direction, as the loader stores it (spec edge case), so the identifier is stable whichever way the arrow was written.

## D6. Cost

`from_source` and `write` are the cost of `normalize --canonical`; the added work is one pass over the units and a hash map of old to new identifiers (only for `--all`) and a set of existing identifiers (for the refusal). The set is of the input's own identifiers, so memory grows with the number of elements, as `check --join` already does.

## D7. The error of `export --dir`

`src/export.rs:678` and `:699` say "a layout directory holds only identified elements". The text gains the two ways forward of spec story 7 (a key property, or export to a file and `identify --all`, since an export writes sequential identifiers); the codes and the exit status are unchanged, and the test that asserts the text is updated.

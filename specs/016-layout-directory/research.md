# Research: the layout directory

- **Hash.** SHA-256, first two bytes, top bits (ADR-022 section 2.3). Written in `layout.rs`; Rust's standard library has none, and a crate would add a dependency for 60 lines. Checked against four published vectors and 129 identifiers from Python.
- **Loading many files.** One `load` per partition file scans the database each time (234 s for 4,096 files and 100,000 elements, against 3 s for one file). Decision: check the directory as a set, then load the joined text once.
- **Memory.** `check DIR` held 146 MB against 694 MB for one file at 100,000 elements, because a lowering of a whole file is larger than the plans of its pieces.
- **Merge evidence.** The scenario harness gives 10 of 16 clean merges (11 of 16 since ADR-021 was amended to a comma after every property, which adds A2) at 16 and at 4,096 files (A4, C1 and C2 now merge since they fall in different files), against 8 for the canonical single file; B3 and C3 are caught.
- **Fixes.** None for `layout.*`: they would move an element or rename a file; the existing fixer works on one file.

# Redesigning `sum`, `merge` and `part` in the language packages

A note, not a decision.

## Where this comes from

`relate-gram` is a Rust crate and command, with packages for Python and TypeScript. The packages have
`sum`, `merge` and `part`, which combine and divide graphs (ADR-024, spec 019). Each is a port of the
Rust code: it takes gram text, or a directory given as named texts with a root file, and returns text
or the files of a layout directory.

The direction stated on 2027-01-01: what the languages share should be defined on frames, or another
in-memory representation, and not on files and directories. The command line does not need a copy in
every language. `normalize`, which rewrites the spelling of strings and keeps layout and comments, is
a behaviour of text, and was removed from both packages (ADR-025).

## What to redesign

- **Inputs and results.** `Source(files, root)` and `Layout(root, files)` describe a directory on disk.
  A package function could instead take and return graphs in memory, and leave files to the caller.
- **`part`.** Its result is a set of file names and texts. The part that is about the graph is the rule
  that puts each element in a partition; naming and writing the files belongs to the command.
- **Comments and layout.** A frame holds neither, and it reads `London`, `` `London` `` and `"London"`
  as one string. Composition keeps comments today (ADR-021 section 2.7), so an in-memory form has to
  carry them, for example as the provenance gram-frame gives beside the frame, or give that up.
- **Gating.** The join rules each input passes first need positions for their errors, which also come
  from provenance.

## A single Rust core with bindings

The redesign could be part of moving the shared work into one Rust core that both packages call,
instead of three implementations held together by conformance cases. SPIKE-022 measured this for text
operations: 2.6 to 5 times faster at 100,000 elements with less memory, and most of the new work in
building and publishing native libraries for each platform. No decision has been taken.

## Open questions

- Is the shared representation a frame, a frame with provenance, or something a core defines?
- Does a core take over `check`, `load` and `fix` too, or composition only?
- Do the current text functions stay for a release beside the new ones?

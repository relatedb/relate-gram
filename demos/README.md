# Demos

Small, runnable examples of what gram is for in Relate: a text form of a graph that you write, review
in git, load into the database, query, and write back out. Each demo is tested: `demos/run.sh` runs them and
compares their output with the `expected.txt` next to them, and CI does the same, so what you read here is
what the library does.

| Demo | The workflow |
|---|---|
| [01-content-graph](01-content-graph/) | **A graph as source data.** A site's posts, authors and tags are a gram file; a program loads it into an in-memory Relate database and answers questions about it with Cypher. In Python and in Node.js, the same program and the same output. The shape of an Astro or Next.js build step. |
| [02-review-in-git](02-review-in-git/) | **Edit with Cypher, review as text.** Change the graph in the database, export it, and see the change as a small diff of a stable text file, the way a reviewer sees it in a pull request. |
| [03-repair-and-gate](03-repair-and-gate/) | **A CI gate that explains itself.** `check` fails a build with the line and a marker under the problem; `fix` repairs what can be repaired mechanically and marks what a person must decide. |
| [04-value-types](04-value-types/) | **The range of value types, and what is lost.** Each accepted kind of value and the Relate type it becomes; what changes on the way back (hex, tags the database does not store); the gram values a data file does not take, and the error for each. |
| [05-concatenate](05-concatenate/) | **Concatenating files.** Gram files without a header record join with `cat`; references resolve across files; what order does; why a file with a record cannot be joined. |
| [06-json-is-gram](06-json-is-gram/) | **Shallow JSON is gram.** Rename a JSON object and it is a gram file with a header record; wrap JSON Lines in parentheses and each object is a node; where JSON goes beyond gram (`null`, exponents, nested objects). |
| [07-csv-to-graph](07-csv-to-graph/) | **CSV to nodes and relationships.** Rows to nodes and a join table to relationships with awk; where quoting, types and identity make a real converter necessary. |
| [08-merge-check](08-merge-check/) | **A merge git accepts and a check rejects.** Two branches edit different files of a graph, git merges them without a conflict, and `check --join` finds the relationship that ends at a node nobody defines. A CI gate or a `pre-merge-commit` hook. |
| [09-multiline-form](09-multiline-form/) | **One property per line.** Two branches change different properties of one node: git conflicts on the one-line export and merges the multiline form. `check --format multiline` reports a file that drifts from it, and `normalize --format multiline` writes the multiline text. |
| [10-layout-directory](10-layout-directory/) | **A graph as a directory of files.** `export --dir` writes a root file and multiline partition files; two branches edit different people and git merges them; `check` on the directory gates the result and reports an element in the wrong file. |
| [11-identify](11-identify/) | **Writers name their own elements.** Two writers add elements without identifiers on two branches; `identify` names them under each writer's prefix and files them by partition; git merges without a conflict and `check` passes. |
| [12-compose-without-tools](12-compose-without-tools/) | **Problem demo: putting graphs together with `cat` and `sed`.** Where `cat` works (disjoint identifiers), and how it fails (two header records, one identifier in two files, format drift, two accounts of one node), and `sed` prefixing that rewrites a property value. Then `sum` and `merge` on the same files. |
| [13-views-with-line-tools](13-views-with-line-tools/) | **Problem demo: line tools on the multiline form and on the stream.** `grep`, `sort` and `split -l` on one property per line, then on one element per line, with `normalize` to move between the views. |
| [14-split-without-tools](14-split-without-tools/) | **Problem demo: cutting a graph into pieces with `awk`.** Pieces that refer to elements they do not hold, and a file name taken from an identifier that leaves the output directory. Then `part` on the same files. |
| [15-gram-profiles](15-gram-profiles/) | **One string in several spellings, and what a tag means.** `grep`, `sed` and `tr` on the spellings, then `check`, `normalize` and `fix` on the same files, and a misspelled type name that is an error while `md` is data. |
| [16-match-without-tools](16-match-without-tools/) | **Problem demo: finding elements with `grep`.** Whole elements on the one-per-line form, and what line tools cannot do: identifiers against strings, one property per line, end nodes, conditions across a relationship, a copied line. |

## Running them

From the repository root, `scripts/dev-setup.sh` does all of the following in one step (and `demos/run.sh` then uses its `.venv`). By hand:

```bash
cargo build --release                                  # the relate-gram command (demos 03, 05 to 16)
python -m venv .venv && . .venv/bin/activate
pip install ./python                                   # the Python package (demos 01, 02, 04)
npm --prefix typescript install && npm --prefix typescript run build
npm --prefix demos/01-content-graph/node install       # the Node demo (demo 01)

demos/run.sh                                           # all demos; or: demos/run.sh 02-review-in-git
```

`RELATE_GRAM` names the `relate-gram` command if it is not at `target/release/relate-gram`, and `PYTHON` the
interpreter. What each demo accepts and rejects is described in [supported gram](../docs/supported-gram.md).

The demos also mark the edges of what the tooling does today. Gaps they found are collected in [the CLI notes](../design/notes/2026-12-08-gram-cli-ideas-from-demos.md).

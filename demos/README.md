# Demos

Three small, runnable examples of what gram is for in Relate: a text form of a graph that you write, review
in git, load into the database, query, and write back out. Each demo is tested: `demos/run.sh` runs them and
compares their output with the `expected.txt` next to them, and CI does the same, so what you read here is
what the library does.

| Demo | The workflow |
|---|---|
| [01-content-graph](01-content-graph/) | **A graph as source data.** A site's posts, authors and tags are a gram file; a program loads it into an in-memory Relate database and answers questions about it with Cypher. In Python and in Node.js, the same program and the same output. The shape of an Astro or Next.js build step. |
| [02-review-in-git](02-review-in-git/) | **Edit with Cypher, review as text.** Change the graph in the database, export it, and see the change as a small diff of a stable text file, the way a reviewer sees it in a pull request. |
| [03-repair-and-gate](03-repair-and-gate/) | **A CI gate that explains itself.** `check` fails a build with the line and a marker under the problem; `fix` repairs what can be repaired mechanically and marks what a person must decide. |

## Running them

From the repository root:

```bash
cargo build --release                                  # the relate-gram command (demo 03)
python -m venv .venv && . .venv/bin/activate
pip install ./python                                   # the Python package (demos 01, 02)
npm --prefix typescript install && npm --prefix typescript run build
npm --prefix demos/01-content-graph/node install       # the Node demo (demo 01)

demos/run.sh                                           # all demos; or: demos/run.sh 02-review-in-git
```

`RELATE_GRAM` names the `relate-gram` command if it is not at `target/release/relate-gram`, and `PYTHON` the
interpreter. What each demo accepts and rejects is described in [supported gram](../docs/supported-gram.md).

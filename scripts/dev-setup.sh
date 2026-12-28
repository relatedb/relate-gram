#!/bin/sh
# One command to build everything locally: the Rust crate, the Python package (in .venv) and the
# TypeScript package, plus the Node demo's dependencies. Afterwards `cargo test`, `pytest python/tests`,
# `npm --prefix typescript test` and `demos/run.sh` all run without further setup (demos/run.sh uses .venv).
#
#   scripts/dev-setup.sh
set -e
root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"

cargo build --release

if command -v uv >/dev/null 2>&1; then
  [ -d .venv ] || uv venv .venv
  uv pip install --python .venv/bin/python ./python pytest
else
  [ -d .venv ] || python3 -m venv .venv
  .venv/bin/python -m pip install --quiet ./python pytest
fi

npm --prefix typescript install
npm --prefix typescript run build
npm --prefix demos/01-content-graph/node install

echo "ready: cargo test; .venv/bin/pytest python/tests; npm --prefix typescript test; demos/run.sh"

#!/bin/sh
# The Node demo. Needs `npm --prefix typescript install && npm --prefix typescript run build`,
# then `npm install` in demos/01-content-graph/node.
cd "$(dirname "$0")/node" && exec node --no-warnings query.mjs

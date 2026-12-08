#!/bin/sh
# The Python demo. Needs `pip install ./python` (the relate-gram package) from the repository root.
exec "${PYTHON:-python3}" "$(dirname "$0")/query.py"

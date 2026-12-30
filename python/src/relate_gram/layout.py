"""The layout of a graph kept as a directory of partition files (ADR-022; ports src/layout.rs).

Only what composition needs: the partition of an identifier, the names of the files, the root
file's record and its checks.
"""

from __future__ import annotations

import hashlib

import gram_frame
from gram_value import IntegerValue, StringValue

from . import diagnostics as code
from .diagnostics import Diagnostic, LineIndex
from .read import BOM, Malformed, read
from .settings import LoadSettings

ROOT_FILE = "root.gram"
ROOT_KIND = "composite-property-graph"
PARTITION_RULE = "sha256"
DEFAULT_FILES = 4096
MAX_FILES = 65_536
_LAYOUT_KEYS = ("kind", "files", "partition")


def valid_files(n: int) -> bool:
    """A power of two from 1 to 65,536."""
    return isinstance(n, int) and not isinstance(n, bool) and 1 <= n <= MAX_FILES and n & (n - 1) == 0


def partition_of(key: str, files: int) -> int:
    """The top bits of the first two bytes of the SHA-256 digest of the key (ADR-022 section 2.3)."""
    top = int.from_bytes(hashlib.sha256(key.encode("utf-8")).digest()[:2], "big")
    return top >> (16 - (files.bit_length() - 1))


def file_name(n: int, files: int) -> str:
    return f"p{n:0{len(format(files - 1, 'x'))}x}.gram"


def _lowered(data: bytes):
    try:
        text = data.decode("utf-8")
    except UnicodeDecodeError:
        return None
    return gram_frame.lower_with_provenance(text)


def root_header(data: bytes) -> list:
    """The `(key, value)` pairs of a root file beyond those that describe the layout: the header
    record of the graph the directory holds (ADR-024 section 2.4)."""
    low = _lowered(data)
    if low is None or not low[0]:
        return []
    return [(k, v) for k, v in low[0][0][2].entries if k not in _LAYOUT_KEYS]


def check_root(data: bytes) -> list[Diagnostic]:
    """The errors of a root file (`layout.root`, ADR-022 section 2.6, and the value and key rules
    of any file's record)."""
    base = len(BOM) if data.startswith(BOM) else 0
    index = LineIndex(data[base:], base)

    def error(message: str, at=None) -> Diagnostic:
        span = index.span(max(at[0] - base, 0), max(at[1] - base, 0)) if at is not None else None
        return Diagnostic.error(code.LAYOUT_ROOT, span, message)

    low = _lowered(data)
    if low is None:
        return [error("the root file is not valid UTF-8")]
    rows, _, provenance = low
    if not rows:
        return [error("the root file has no record")]
    entries = dict(rows[0][2].entries)
    at = {p.key: p.value_span for p in provenance.props if p.row == 0}
    out: list[Diagnostic] = []

    kind = entries.get("kind")
    if not (isinstance(kind, StringValue) and kind.value == ROOT_KIND):
        out.append(error(f"the root file's `kind` must be `{ROOT_KIND}`", at.get("kind")))
    files = entries.get("files")
    if files is None:
        out.append(error("the root file has no `files`: the number of partition files"))
    elif not (isinstance(files, IntegerValue) and valid_files(files.value)):
        found = str(files.value) if isinstance(files, IntegerValue) else "that value"
        out.append(error(f"`files` must be a power of two from 1 to {MAX_FILES}, found {found}", at.get("files")))
    partition = entries.get("partition")
    if partition is None:
        out.append(error(f"the root file has no `partition`; this tool knows only `{PARTITION_RULE}`"))
    elif not (isinstance(partition, StringValue) and partition.value == PARTITION_RULE):
        shown = partition.value if isinstance(partition, StringValue) else "that value"
        out.append(error(f"`partition` is `{shown}`; this tool knows only `{PARTITION_RULE}`", at.get("partition")))
    try:
        plan = read(data, LoadSettings())
        out += [d for d in plan.diagnostics if d.is_error() and d.code != code.FILE_KIND]
    except Malformed as e:
        out += e.diagnostics
    if len(rows) > 1:
        first = provenance.rows[1].span if len(provenance.rows) > 1 else None
        out.append(error("the root file holds the record only; elements belong in partition files", first))
    return out

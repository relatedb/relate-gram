#!/usr/bin/env python3
"""SPIKE-019: the note's series A to C (SPIKE-011's harness) on partition files.

usage: run19ac.py GRAMTOOL RELATE_GRAM WORKDIR

Adds layouts to SPIKE-011's: P partition files (P = 2, 4, 16) chosen by a hash of the node's
identifier, a relationship with its source node. Each is written in two formats: one element per line
(`parts-line-P`) and one property per line, sorted keys, a blank line between properties
(`parts-props-P`, SPIKE-011's file-per-element-props format). SPIKE-011's own rows for one file and
one file per element bracket them. Results go to WORKDIR/results.json, edits.json and tools.json.
"""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "..", "SPIKE-011-gram-layouts", "harness"))
import layouts  # noqa: E402
import run11  # noqa: E402


class PartLayout(layouts.Layout):
    def __init__(self, name, parts, **kw):
        super().__init__(name, **kw)
        self.parts = parts

    def file_of(self, kind, key, el):
        node = key if kind == "node" else el["src"]
        return f"parts/{int(layouts.h(node), 16) % self.parts:02d}.gram"


NEW = []
for p in (2, 4, 16):
    NEW.append(PartLayout(f"parts-line-{p}", p))
    NEW.append(PartLayout(f"parts-props-{p}", p, lines="props-lead", sep="\n\n\n", keys="sorted", spaced=True))
layouts.LAYOUTS[:] = NEW

if __name__ == "__main__":
    run11.main()

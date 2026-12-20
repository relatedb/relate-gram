#!/usr/bin/env python3
"""SPIKE-019: SPIKE-018's swarm on layouts partitioned by identifier prefix, at two granularities and
in two formats.

usage: run19.py WORK --layout L --n N [--slicing S] [--overlap X] [--order O] [--out FILE]

Layouts (all sorted by identifier in each file; a relationship lives with its source node's prefix):
  parts        SPIKE-018's: 256 prefixes, one element per line
  props256     256 prefixes, one property per line, sorted keys, a blank line between properties and
               two between elements (SPIKE-011's best property format)
  parts4096    4,096 prefixes in 256 directories, one element per line
  props4096    4,096 prefixes, one property per line
  elements     SPIKE-018's: one file per element, one property per line
"""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "..", "SPIKE-018-scale-and-swarms", "harness"))
import run18  # noqa: E402
from run18 import layouts, model  # noqa: E402

Base = run18.Layout


class Layout(Base):
    def __init__(self, name):
        if name in ("parts", "elements"):
            Base.__init__(self, name)
            self.props = self.files == "element"
            self.prefixes = None
        else:
            self.name, self.driver, self.files = name, False, "prefix"
            self.props = name.startswith("props")
            self.prefixes = int(name.lstrip("propsart"))
        # Two blank lines between elements whose properties are separated by one.
        self.sep = "\n\n\n" if self.props and self.files != "element" else "\n"
        self.owners = self.props

    def path(self, eid, kind):
        if self.prefixes is None:
            return Base.path(self, eid, kind)
        q = int(eid[1:7]) * self.prefixes // run18.NODES
        if self.prefixes <= 256:
            return f"parts/{q:03d}.gram"
        return f"parts/{q // 16:03d}/{q:04d}.gram"

    def block(self, eid, kind, el):
        if self.props:
            return "\n".join(layouts.render(kind, eid, el, "props-lead", "sorted", True))
        return model.node_line(eid, el) if kind == "node" else model.rel_line(eid, el)


run18.Layout = Layout

if __name__ == "__main__":
    run18.main()

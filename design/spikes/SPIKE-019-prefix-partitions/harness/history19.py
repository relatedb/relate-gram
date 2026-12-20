#!/usr/bin/env python3
"""SPIKE-019: SPIKE-018's history run (1,000 commits of five property edits) on run19.py's layouts.

usage: history19.py WORK --layout L [--out FILE]   (the options of history18.py)
"""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
import run19  # noqa: E402,F401  (installs the layouts into run18)
sys.path.insert(0, os.path.join(HERE, "..", "..", "SPIKE-018-scale-and-swarms", "harness"))
import history18  # noqa: E402

if __name__ == "__main__":
    history18.main()

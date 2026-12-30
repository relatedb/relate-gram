"""Graphs for the benchmark: two thirds nodes with two properties, one third relationships."""
import sys


def graph(elements: int) -> str:
    rels = elements // 3
    nodes = elements - rels
    return "".join(f'(n{i}:A {{name: "x{i}", v: {i}}})\n' for i in range(nodes)) + "".join(
        f"(n{i})-[`n{i}~r`:T]->(n{i + 1})\n" for i in range(rels)
    )

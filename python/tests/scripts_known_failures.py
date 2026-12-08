"""Run `check` over every conformance reject and load case with the scan OFF (pure frame) and print
the cases whose result disagrees with the case, as `case-id<TAB>reason`.

    python tests/scripts_known_failures.py [--write]     # --write refreshes known-failures-candidates.txt
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

from relate_gram import profile
from relate_gram.check import check
from relate_gram.settings import LoadSettings, TagPolicy

HERE = Path(__file__).resolve().parent
COLL = HERE.parents[1] / "conformance"
ISSUE = "gram-data/gram-frame#21"


def _items(text: str, kind: str) -> list[tuple]:
    out = []
    for m in re.finditer(r"\(:%s \{([^}]*)\}\)" % kind, text):
        f = dict(re.findall(r'(\w+): ("?[^,"]*"?)', m.group(1)))
        c = f["code"].strip('"')
        if c.startswith(("load.", "match.")):
            continue
        out.append((c, int(f["line"]) if "line" in f else None, int(f["column"]) if "column" in f else None,
                    int(f["offset"]) if "offset" in f else None))
    return out


def _settings(text: str) -> LoadSettings:
    kw = {}
    if m := re.search(r'tags:\s*"(\w+)"', text):
        kw["tags"] = TagPolicy(m.group(1))
    if m := re.search(r'nodeIdProperty:\s*"([^"]+)"', text):
        kw["node_id_property"] = m.group(1)
    return LoadSettings(**kw)


def _reason(want_codes, got_codes, positions: bool) -> str:
    if want_codes != got_codes:
        missing = sorted(want_codes - got_codes)
        extra = sorted(got_codes - want_codes)
        return f"code: frame cannot decide {missing or ''}{' extra ' + str(extra) if extra else ''} ({ISSUE})"
    return f"position: Rust places it from provenance; frame gives none or the element span ({ISSUE})"


def disagreements() -> list[tuple[str, str]]:
    profile.USE_SOURCE_SCAN = False
    out = []
    for kind in ("reject", "load"):
        for case in sorted((COLL / kind).iterdir()):
            text = (case / "case.gram").read_text()
            want_e, want_w = _items(text, "Error"), _items(text, "Warning")
            if kind == "reject":
                if (any(c.startswith("match.") for c, *_ in _items(text, "Error")) or "!vector-16-bit" in text
                        or "transaction: true" in text or not want_e):
                    continue
                f = next((case / n for n in ("input.txt", "input.bin") if (case / n).exists()))
            else:
                if (case / "start.cypher").exists():
                    want_w = []
                f = case / "input.txt"
            report = check(f.read_bytes(), _settings(text))
            got_e = [(d.code, d.span.line, d.span.column, d.span.start) if d.span else (d.code, None, None, None)
                     for d in report.diagnostics if d.is_error()]
            got_w = [(d.code, d.span.line, d.span.column, d.span.start) if d.span else (d.code, None, None, None)
                     for d in report.diagnostics if not d.is_error()]
            if kind == "load" and (case / "start.cypher").exists():
                got_w = []
            for want, got in ((want_e, got_e), (want_w, got_w)):
                if sorted(want, key=str) != sorted(got, key=str):
                    code_diff = {w[0] for w in want} != {g[0] for g in got}
                    out.append((f"{kind}/{case.name}", _reason({w[0] for w in want}, {g[0] for g in got}, not code_diff)))
                    break
    return out


if __name__ == "__main__":
    rows = disagreements()
    for case, reason in rows:
        print(f"{case}\t{reason}")
    codes = sum(r.startswith("code") for _, r in rows)
    print(f"# {len(rows)} disagree: {codes} on codes, {len(rows) - codes} on position only", file=sys.stderr)
    if "--write" in sys.argv:
        (HERE / "known-failures-candidates.txt").write_text("".join(f"{c}\t{r}\n" for c, r in rows))

"""Running the whole collection in one pass (ADR-015 section 2.6; port of suite.rs).

Probe the capabilities, run each applicable case, decide its status against the known failures.
A pass is one state of Relate's 16-bit preview flag, which the process sets before its first
connection, because the flag is process-wide: `python -m conformance.suite --pass flag-set --out F`
runs one pass in this interpreter and writes JSON; `run_passes` in the caller starts one child
interpreter per pass.
"""

from __future__ import annotations

import argparse
import json
import os
import subprocess
import sys
import traceback
from pathlib import Path

from . import capabilities, collection, compose, export, fix, load, reject
from .case import ALL_KINDS, Case, Kind, read_case
from .results import Status, decide, known_failures, merge, results_text

PASSES = {"flag-unset": None, "flag-set": "float16-coordinate-types"}

#: Package-own files, beside the runner's tests.
OWN_KNOWN_FAILURES = collection.TESTS_DIR / "known-failures.gram"
OWN_DECLARED = collection.TESTS_DIR / "declared-capabilities.gram"
RESULTS = collection.PYTHON_DIR / "conformance-results.gram"


def run_case(case: Case) -> str | None:
    """None on success, else the failure message. Any exception from the package is a failure."""
    try:
        if case.kind is Kind.REJECT:
            return reject.run_reject(case)
        if case.kind is Kind.LOAD:
            return load.run_load(case)
        if case.kind is Kind.EXPORT:
            return export.run_export(case)
        if case.kind is Kind.IDENTIFY:
            return "identify is not offered by this package"
        if case.kind in (Kind.SUM, Kind.MERGE, Kind.PART):
            return compose.run_compose(case)
        if case.kind is Kind.NORMALIZE:
            return "normalize is not offered by this package"
        return fix.run_fix(case)
    except (ImportError, NotImplementedError) as e:
        return f"package: {type(e).__name__}: {e}"
    except Exception as e:
        tb = traceback.extract_tb(e.__traceback__)
        where = f" ({tb[-1].filename.rsplit('/', 1)[-1]}:{tb[-1].lineno})" if tb else ""
        return f"{type(e).__name__}: {e}{where}"


def read_all(path: Path, default: str = "") -> str:
    return path.read_text(encoding="utf-8") if path.exists() else default


def probed_capabilities() -> set[str]:
    """The capabilities of this process's Relate and driver: the probes of the collection, then the declared files."""
    root = collection.root()
    present = capabilities.probe((root / "capabilities.gram").read_text(encoding="utf-8"))
    for declared in (root / "declared-capabilities.gram", OWN_DECLARED):
        if declared.exists():
            present = capabilities.apply_declared(present, declared.read_text(encoding="utf-8"))
    return present


def run_pass() -> dict:
    """Run every case once in this process. The result is JSON-able: statuses and failure messages."""
    root = collection.root()
    present = probed_capabilities()
    known = known_failures((root / "known-failures.gram").read_text(encoding="utf-8"))
    if OWN_KNOWN_FAILURES.exists():
        known.update(known_failures(OWN_KNOWN_FAILURES.read_text(encoding="utf-8")))
    rows, failures = [], {}
    for kind in ALL_KINDS:
        for id_, d in collection.cases(kind):
            name = f"{kind.dir}/{id_}"
            try:
                case = read_case(d, kind, id_)
            except ValueError as e:
                rows.append([name, Status.FAILED.value])
                failures[name] = str(e)
                continue
            applies = capabilities.applicable(case.requires, present) and all(
                o in present for o in capabilities.operations(case)
            )
            outcome = run_case(case) if applies else None
            status, why = decide(applies, outcome, applies, known.get(name))
            if why:
                failures[name] = why
            rows.append([name, status.value])
    return {"rows": rows, "failures": failures, "capabilities": sorted(present)}


def run_passes() -> dict[str, dict]:
    """Start one child interpreter per pass (both at once) and read what each wrote."""
    procs = {}
    for name, flag in PASSES.items():
        env = dict(os.environ)
        env.pop("RELATE_PREVIEW", None)
        if flag:
            env["RELATE_PREVIEW"] = flag
        env["PYTHONPATH"] = os.pathsep.join(filter(None, [str(collection.TESTS_DIR), env.get("PYTHONPATH")]))
        out = collection.PYTHON_DIR / f".conformance-{name}.json"
        procs[name] = (
            subprocess.Popen(
                [sys.executable, "-m", "conformance.suite", "--pass", name, "--out", str(out)],
                env=env,
                cwd=collection.TESTS_DIR,
                stdout=subprocess.PIPE,
                stderr=subprocess.STDOUT,
                text=True,
            ),
            out,
        )
    results = {}
    for name, (p, out) in procs.items():
        log, _ = p.communicate()
        if p.returncode != 0 or not out.exists():
            raise RuntimeError(f"the {name} pass did not run (exit {p.returncode}):\n{log}")
        results[name] = json.loads(out.read_text(encoding="utf-8"))
        out.unlink()
    return results


def combine(results: dict[str, dict]) -> tuple[list[tuple[str, Status]], dict[str, str]]:
    """One status per case over the passes, and the failure messages (prefixed with the pass)."""
    by_case: dict[str, list[Status]] = {}
    order: list[str] = []
    failures: dict[str, str] = {}
    for name, r in results.items():
        for case, status in r["rows"]:
            if case not in by_case:
                order.append(case)
            by_case.setdefault(case, []).append(Status(status))
        for case, why in r["failures"].items():
            failures.setdefault(case, f"{why} [{name}]")
    return [(c, merge(by_case[c])) for c in order], failures


def write_results(rows: list[tuple[str, Status]], results: dict[str, dict]) -> None:
    version = (collection.root() / "VERSION").read_text(encoding="utf-8").strip()
    RESULTS.write_text(results_text(rows, version), encoding="utf-8")
    for name, r in results.items():
        per_pass = [(c, Status(s)) for c, s in r["rows"]]
        (collection.PYTHON_DIR / f"conformance-results-{name}.gram").write_text(
            results_text(per_pass, version), encoding="utf-8"
        )


def summary(rows: list[tuple[str, Status]]) -> str:
    counts = {s: sum(1 for _, st in rows if st is s) for s in Status}
    line = f"conformance: {len(rows)} cases"
    for s in Status:
        line += f", {counts[s]} {s.value}"
    return line


def _engine_knows_flag() -> bool:
    """Whether the installed Relate accepts the value set in `RELATE_PREVIEW` (it is read at the first connection)."""
    import relate

    try:
        relate.connect(":memory:").close()
        return True
    except Exception as e:  # noqa: BLE001
        if "unknown preview feature" in str(e):
            return False
        raise


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--pass", dest="pass_name", choices=sorted(PASSES), required=True)
    ap.add_argument("--out", required=True)
    args = ap.parse_args()
    # The flag is process-wide and read at the first connection: set it before any is made.
    os.environ.pop("RELATE_PREVIEW", None)
    if PASSES[args.pass_name]:
        os.environ["RELATE_PREVIEW"] = PASSES[args.pass_name]
        if not _engine_knows_flag():
            # A Relate release without the preview (relate-db 1.6 dropped 16-bit vectors) refuses to connect with it
            # set. This pass then runs without it: the `vector-16-bit` probe finds the capability absent, and the
            # cases that need it are not applicable.
            os.environ.pop("RELATE_PREVIEW")
    result = run_pass()
    Path(args.out).write_text(json.dumps(result), encoding="utf-8")


if __name__ == "__main__":
    main()

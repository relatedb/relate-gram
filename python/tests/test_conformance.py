"""Runs the conformance collection (ADR-015, ADR-017) against the package, in both passes of the 16-bit flag.

Rules: a case that fails and is not a known failure fails its test; a known failure that passes
fails its test (it is reported `failed` with the reason to remove it). CONFORMANCE_REPORT_ONLY=1 only
writes `python/conformance-results.gram` and prints a summary, without failing, for use while the
package is incomplete.
"""

from __future__ import annotations

import os

import pytest

from conformance import collection, suite
from conformance.case import ALL_KINDS
from conformance.results import Status

REPORT_ONLY = os.environ.get("CONFORMANCE_REPORT_ONLY") == "1"
CASE_IDS = [f"{k.dir}/{i}" for k in ALL_KINDS for i, _ in collection.cases(k)]


@pytest.fixture(scope="session")
def conformance_run():
    results = suite.run_passes()
    rows, failures = suite.combine(results)
    suite.write_results(rows, results)
    return {"rows": dict(rows), "ordered": rows, "failures": failures, "passes": results}


def test_summary_and_results_file(conformance_run, capsys):
    rows = conformance_run["ordered"]
    failing = [c for c, s in rows if s is Status.FAILED]
    with capsys.disabled():
        print()
        print(suite.summary(rows))
        for name, r in conformance_run["passes"].items():
            counts = {}
            for _, s in r["rows"]:
                counts[s] = counts.get(s, 0) + 1
            print(f"  {name}: " + ", ".join(f"{n} {s}" for s, n in sorted(counts.items())))
        if REPORT_ONLY:
            print(f"failing cases ({len(failing)}):")
            for c in failing:
                print(f"  {c}")
    listed = [
        line.split('case: "', 1)[1].split('"', 1)[0]
        for line in suite.RESULTS.read_text(encoding="utf-8").splitlines()
        if line.startswith("(:Result")
    ]
    assert listed == CASE_IDS, "the results file must list every case, in collection order"


@pytest.mark.skipif(REPORT_ONLY, reason="CONFORMANCE_REPORT_ONLY=1")
@pytest.mark.parametrize("case_id", CASE_IDS)
def test_case(case_id, conformance_run):
    status = conformance_run["rows"][case_id]
    assert status is not Status.FAILED, conformance_run["failures"].get(case_id, "failed")

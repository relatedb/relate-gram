"""Statuses, known failures and the results file (ADR-015 section 2.6; port of results.rs)."""

from __future__ import annotations

import enum

from .case import text_of
from .gramread import CaseFileError, parse_gram_with_header, props_dict


class Status(enum.Enum):
    PASSED = "passed"
    FAILED = "failed"
    #: A known failure that failed, as it must.
    SKIPPED = "skipped"
    NOT_APPLICABLE = "not-applicable"


def known_failures(text: str) -> dict[str, tuple[str, str]]:
    """`(:KnownFailure {case, reason, issue})` nodes, by case (`kind/id`): (reason, issue)."""
    _, patterns = parse_gram_with_header(text)
    out = {}
    for p in patterns:
        props = props_dict(p.value.properties)

        def get(k: str) -> str:
            v = text_of(props.get(k))
            if v is None:
                raise CaseFileError(f"a KnownFailure needs a `{k}`")
            return v

        out[get("case")] = (get("reason"), get("issue"))
    return out


def decide(
    applicable: bool,
    outcome: str | None,
    ran: bool,
    known: tuple[str, str] | None,
) -> tuple[Status, str | None]:
    """The status of one case, and why it failed if it did. `outcome` is the failure message of the
    run, or None when it succeeded; `ran` is False when the case was not run."""
    if not applicable:
        return Status.NOT_APPLICABLE, None
    err = outcome if ran else None
    if err is None and known is None:
        return Status.PASSED, None
    if err is not None and known is None:
        return Status.FAILED, err
    if err is not None:
        return Status.SKIPPED, None
    return Status.FAILED, (
        f"this known failure passed (reason given: {known[0]}); remove it from known-failures.gram"
    )


def merge(statuses: list[Status]) -> Status:
    """One status for a case run in several passes: failed, then skipped, then passed."""
    for s in (Status.FAILED, Status.SKIPPED, Status.PASSED):
        if s in statuses:
            return s
    return Status.NOT_APPLICABLE


def results_text(rows: list[tuple[str, Status]], version: str) -> str:
    """The text of a results file: one `Result` per case, in the shape of gram-value's results."""
    out = ['{kind: "conformance-results"}\n']
    for case, status in rows:
        out.append(f'(:Result {{case: "{case}", status: "{status.value}", version: "{version}"}})\n')
    return "".join(out)

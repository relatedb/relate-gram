"""The fixed text of every `fix` case is a fixed point (port of `fixed_text_is_a_fixed_point` in tests/conformance.rs)."""

import pytest

from conformance import collection
from conformance.case import Kind, read_case
from conformance.fix import run_fix_is_a_fixed_point

CASES = collection.cases(Kind.FIX)


def test_the_collection_has_fix_cases():
    assert CASES


@pytest.mark.parametrize("id_,dir_", CASES, ids=[i for i, _ in CASES])
def test_fixed_text_is_a_fixed_point(id_, dir_):
    case = read_case(dir_, Kind.FIX, id_)
    assert run_fix_is_a_fixed_point(case) is None

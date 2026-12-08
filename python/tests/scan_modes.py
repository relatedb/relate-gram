"""A fixture that runs a test with `profile.USE_SOURCE_SCAN` both True and False."""

import pytest

from relate_gram import profile


@pytest.fixture(autouse=True, params=[True, False], ids=["scan", "noscan"])
def scan_mode(request, monkeypatch):
    monkeypatch.setattr(profile, "USE_SOURCE_SCAN", request.param)
    return request.param

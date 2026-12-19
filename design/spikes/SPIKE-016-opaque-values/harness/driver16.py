"""SPIKE-014's merge driver, with `embedding` values written back as they were read (not quoted)."""

import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "..", "SPIKE-014-merge-driver", "harness"))

import driver  # noqa: E402

model = driver.model
_fmt = model.fmt_value


def fmt_value(v):
    if isinstance(v, str) and v.startswith("embedding`") and v.endswith("`"):
        return v
    return _fmt(v)


model.fmt_value = fmt_value

if __name__ == "__main__":
    sys.exit(driver.main())

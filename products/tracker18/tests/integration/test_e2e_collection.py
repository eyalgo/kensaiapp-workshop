"""Integration test of the collection rule for the end-to-end folder (layer 2), through pytest's own
`pytester`, as a subprocess run.

Checks SRS NFR-11 (the end-to-end run drives each of the three browsers) and acceptance criterion
AC-2 (the suite's end-to-end layer). NFDR QC-82 is the rule: the end-to-end tests need real
browsers, so a run of `tests/` collects none of them and they run only where the command names
`tests/e2e/`. The run is collect-only and keeps pytest's cache provider off, so it starts nothing
and writes no cache into the product.
"""

from __future__ import annotations

import sys
from pathlib import Path

import pytest

TESTS_FOLDER = Path(__file__).resolve().parent.parent
END_TO_END_PREFIX = "tests/e2e/"
UNIT_PREFIX = "tests/unit/"


def test_no_collected_id_lies_under_the_end_to_end_folder(pytester: pytest.Pytester) -> None:
    result = pytester.run(
        sys.executable,
        "-m",
        "pytest",
        str(TESTS_FOLDER),
        "--collect-only",
        "-q",
        "-p",
        "no:cacheprovider",
    )
    collected = [line for line in result.stdout.str().splitlines() if "::" in line]
    assert any(UNIT_PREFIX in line for line in collected)
    assert not [line for line in collected if END_TO_END_PREFIX in line]

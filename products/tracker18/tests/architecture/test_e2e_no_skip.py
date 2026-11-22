"""Layer-6 walk that holds the end-to-end harness to no skip, keyed to any browser.

Checks SRS NFR-11 (the end-to-end run drives each of the three browsers) and acceptance criterion
AC-2 (the suite's end-to-end layer). NFDR QC-82 is the rule: a leg whose browser cannot start
fails and does not skip, so no module under `tests/e2e/` skips or marks as an expected failure a
test, a leg or a parameter. Every end-to-end test runs once for each leg, so any skip counts as
keyed to a browser. The one thing let through is a skip whose condition names Safari and checks
that the platform is not macOS, because Safari off macOS is not a leg a run can drive. The walk
reads every module as a syntax tree through the shared reader, and each case plants a copy under a
temporary directory to show the walk can fail.
"""

from __future__ import annotations

from collections.abc import Callable
from pathlib import Path

import pytest

SKIPPING_NAMES = ("skip", "skipif", "xfail", "importorskip")
SKIP_IF = "skipif"
SAFARI = "safari"
MAC_NAMES = ("darwin", "mac")


def findings(*arguments):
    raise NotImplementedError


def planted(end_to_end_walk_of: Callable, root: Path, source: str) -> list[str]:
    target = root / "tests" / "e2e" / "planted.py"
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text(source, encoding="utf-8")
    return findings(end_to_end_walk_of(root).modules())


def test_the_harness_as_it_stands_passes(end_to_end_walk_of: Callable) -> None:
    assert findings(end_to_end_walk_of().modules()) == []


def test_a_planted_skipif_keyed_to_firefox_fails(
    end_to_end_walk_of: Callable, tmp_path: Path
) -> None:
    source = (
        "import pytest\n\n"
        '@pytest.mark.skipif(BROWSER == "Firefox", reason="not here")\n'
        "def test_x():\n    pass\n"
    )
    assert planted(end_to_end_walk_of, tmp_path, source)


def test_a_planted_pytest_skip_call_fails(end_to_end_walk_of: Callable, tmp_path: Path) -> None:
    source = 'import pytest\n\ndef test_x():\n    pytest.skip("no browser")\n'
    assert planted(end_to_end_walk_of, tmp_path, source)


def test_a_planted_skip_marker_and_an_imported_skip_fail(
    end_to_end_walk_of: Callable, tmp_path: Path
) -> None:
    marker = "import pytest\n\n@pytest.mark.skip\ndef test_x():\n    pass\n"
    imported = 'from pytest import skip\n\ndef test_x():\n    skip("no browser")\n'
    assert planted(end_to_end_walk_of, tmp_path, marker)
    assert planted(end_to_end_walk_of, tmp_path, imported)


def test_a_planted_xfail_fails(end_to_end_walk_of: Callable, tmp_path: Path) -> None:
    source = "import pytest\n\n@pytest.mark.xfail\ndef test_x():\n    pass\n"
    assert planted(end_to_end_walk_of, tmp_path, source)


def test_a_planted_param_with_a_skip_mark_fails(
    end_to_end_walk_of: Callable, tmp_path: Path
) -> None:
    source = (
        "import pytest\n\n"
        '@pytest.mark.parametrize("leg", [pytest.param("Safari", marks=pytest.mark.skip)])\n'
        "def test_x(leg):\n    pass\n"
    )
    assert planted(end_to_end_walk_of, tmp_path, source)


def test_a_planted_skip_of_safari_off_macos_passes(
    end_to_end_walk_of: Callable, tmp_path: Path
) -> None:
    source = (
        "import sys\nimport pytest\n\n"
        '@pytest.mark.skipif(LEG == "Safari" and sys.platform != "darwin", reason="a Mac only")\n'
        "def test_x():\n    pass\n"
    )
    assert planted(end_to_end_walk_of, tmp_path, source) == []


def test_a_planted_skip_naming_safari_but_no_platform_check_fails(
    end_to_end_walk_of: Callable, tmp_path: Path
) -> None:
    source = (
        "import pytest\n\n"
        '@pytest.mark.skipif(LEG == "Safari", reason="not wanted")\n'
        "def test_x():\n    pass\n"
    )
    assert planted(end_to_end_walk_of, tmp_path, source)


def test_a_folder_with_no_module_fails(end_to_end_walk_of: Callable, tmp_path: Path) -> None:
    (tmp_path / "tests" / "e2e").mkdir(parents=True)
    with pytest.raises(AssertionError):
        findings(end_to_end_walk_of(tmp_path).modules())

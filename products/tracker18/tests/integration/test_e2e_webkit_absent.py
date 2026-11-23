"""Integration test of the WebKit leg on a machine that holds no WebKit build (layer 2), through
pytest's own `pytester`, as a subprocess run of `tests/e2e/` itself.

Checks SRS NFR-11 (the end-to-end run drives each of the three browsers) and acceptance criterion
AC-2 (the suite's end-to-end layer). NFDR QC-76 (a leg never fetches what it lacks) and QC-82 (no
leg is skipped for what the machine lacks) are the rules: when the folder `PLAYWRIGHT_BROWSERS_PATH`
names holds no WebKit build, every WebKit test ends as an error at setup, none is skipped or passed,
and the error names the install step, that folder and the setting. The run selects the WebKit leg
alone, so it starts no Chrome or Firefox leg and needs no image or container runtime. Nothing is
fetched: the folder stays empty.
"""

from __future__ import annotations

import sys
from pathlib import Path

import pytest

PRODUCT_ROOT = Path(__file__).resolve().parent.parent.parent
END_TO_END_FOLDER = PRODUCT_ROOT / "tests" / "e2e"
SELECTED_LEG = "webkit"
SETTING = "PLAYWRIGHT_BROWSERS_PATH"
INSTALL_STEP = "uv run playwright install webkit"
ERROR_HEADING = " ERROR at setup of "
SUMMARY_HEADING = " short test summary info "


@pytest.fixture
def empty_browser_folder(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> Path:
    """An empty folder, named by the run's `PLAYWRIGHT_BROWSERS_PATH`, so it holds no build."""
    folder = tmp_path / "browsers"
    folder.mkdir()
    monkeypatch.setenv(SETTING, str(folder))
    return folder


def run_the_webkit_leg(pytester: pytest.Pytester) -> pytest.RunResult:
    return pytester.run(
        sys.executable,
        "-m",
        "pytest",
        str(END_TO_END_FOLDER),
        "-k",
        SELECTED_LEG,
        "-p",
        "no:cacheprovider",
    )


def error_reports(output: str) -> list[str]:
    """The report of each setup error, read off the run's output."""
    return [
        section.partition("\n")[2].split(SUMMARY_HEADING)[0]
        for section in output.split(ERROR_HEADING)[1:]
    ]


def test_a_webkit_leg_with_no_build_errors_at_setup_for_every_webkit_test_and_names_the_install_step_the_folder_and_the_setting(
    pytester: pytest.Pytester, empty_browser_folder: Path
) -> None:
    result = run_the_webkit_leg(pytester)
    outcomes = result.parseoutcomes()
    assert outcomes.get("errors", 0) >= 1, "no WebKit test was collected"
    assert set(outcomes) <= {"errors", "deselected", "warning", "warnings"}
    reports = error_reports(result.stdout.str())
    assert len(reports) == outcomes["errors"]
    for report in reports:
        assert INSTALL_STEP in report
        assert str(empty_browser_folder) in report
        assert SETTING in report
    assert list(empty_browser_folder.iterdir()) == []

"""Integration tests of an end-to-end run on a machine with no container runtime (layer 2), through
pytest's own `pytester`, as a subprocess run of `tests/e2e/` itself.

Checks SRS NFR-11 (the end-to-end run drives each of the three browsers) and acceptance criterion
AC-2 (the suite's end-to-end layer). NFDR QC-82 (no leg is skipped for what the machine lacks) and
QC-88 (the run reaches one container runtime through one socket) are the rules: when nothing
listens at the socket `DOCKER_HOST` names, the Chrome leg and the Firefox leg each end in an error
that names `DOCKER_HOST` and that path, and neither ends as a skip. The run selects Chrome and
Firefox only, so it needs no browser and no image. A test that opens a page errors once in each
selected leg, so the count the run reports is read from the run's own collection of the same
folder and the same selection, and never fixed in this file.
"""

from __future__ import annotations

import sys
from pathlib import Path

import pytest

PRODUCT_ROOT = Path(__file__).resolve().parent.parent.parent
END_TO_END_FOLDER = PRODUCT_ROOT / "tests" / "e2e"
SELECTED_LEGS = "chrome or firefox"
SETTING = "DOCKER_HOST"
ERROR_HEADING = " ERROR at setup of "
SUMMARY_HEADING = " short test summary info "


@pytest.fixture
def silent_socket(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> Path:
    """A path where nothing listens, named by the run's `DOCKER_HOST`."""
    socket = tmp_path / "nothing-listens-here.sock"
    monkeypatch.setenv(SETTING, str(socket))
    return socket


def run_the_legs(pytester: pytest.Pytester, *options: str) -> pytest.RunResult:
    return pytester.run(
        sys.executable,
        "-m",
        "pytest",
        str(END_TO_END_FOLDER),
        "-k",
        SELECTED_LEGS,
        "-p",
        "no:cacheprovider",
        *options,
    )


def ids_collected(pytester: pytest.Pytester) -> int:
    """How many test ids a collection of the folder lists under the same selection."""
    listing = run_the_legs(pytester, "--collect-only", "-q").stdout.lines
    return len([line for line in listing if "::" in line])


def error_of_each_leg(output: str) -> dict[str, str]:
    """The report of each leg's setup error, by the leg's id, read off the run's output."""
    reports: dict[str, str] = {}
    for section in output.split(ERROR_HEADING)[1:]:
        heading, _, report = section.partition("\n")
        leg = heading.partition("[")[2].partition("]")[0]
        reports[leg] = report.split(SUMMARY_HEADING)[0]
    return reports


def test_chrome_and_firefox_each_fail_naming_docker_host_when_nothing_listens(
    pytester: pytest.Pytester, silent_socket: Path
) -> None:
    result = run_the_legs(pytester)
    reports = error_of_each_leg(result.stdout.str())
    assert sorted(reports) == ["chrome", "firefox"]
    for report in reports.values():
        assert SETTING in report
        assert str(silent_socket) in report


def test_neither_leg_is_skipped_when_nothing_listens(
    pytester: pytest.Pytester, silent_socket: Path
) -> None:
    expected = ids_collected(pytester)
    result = run_the_legs(pytester)
    outcomes = result.parseoutcomes()
    assert expected > 0
    assert outcomes.get("errors") == expected
    assert "skipped" not in outcomes
    assert "passed" not in outcomes

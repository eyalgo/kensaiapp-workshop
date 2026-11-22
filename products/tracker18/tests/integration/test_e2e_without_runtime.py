"""Integration tests of an end-to-end run on a machine with no container runtime (layer 2), through
pytest's own `pytester`, as a subprocess run of `tests/e2e/` itself.

Checks SRS NFR-11 (the end-to-end run drives each of the three browsers) and acceptance criterion
AC-2 (the suite's end-to-end layer). NFDR QC-82 (no leg is skipped for what the machine lacks) and
QC-88 (the run reaches one container runtime through one socket) are the rules: when nothing
listens at the socket `DOCKER_HOST` names, the Chrome leg and the Firefox leg each end in an error
that names `DOCKER_HOST` and that path, and neither ends as a skip. The run selects Chrome and
Firefox only, so it needs no browser and no image.
"""

from __future__ import annotations

import sys
from pathlib import Path

import pytest

PRODUCT_ROOT = Path(__file__).resolve().parent.parent.parent
END_TO_END_FOLDER = PRODUCT_ROOT / "tests" / "e2e"
SELECTED_LEGS = "chrome or firefox"
SETTING = "DOCKER_HOST"


@pytest.fixture
def silent_socket(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> Path:
    """A path where nothing listens, named by the run's `DOCKER_HOST`."""
    socket = tmp_path / "nothing-listens-here.sock"
    monkeypatch.setenv(SETTING, str(socket))
    return socket


def run_the_legs(pytester: pytest.Pytester) -> pytest.RunResult:
    return pytester.run(
        sys.executable,
        "-m",
        "pytest",
        str(END_TO_END_FOLDER),
        "-k",
        SELECTED_LEGS,
        "-p",
        "no:cacheprovider",
    )


def test_chrome_and_firefox_each_fail_naming_docker_host_when_nothing_listens(
    pytester: pytest.Pytester, silent_socket: Path
) -> None:
    result = run_the_legs(pytester)
    output = result.stdout.str()
    assert output.count(f"no container runtime answered at {silent_socket}") >= 2
    assert output.count(SETTING) >= 2
    assert "test_the_first_page_opens[chrome]" in output
    assert "test_the_first_page_opens[firefox]" in output


def test_neither_leg_is_skipped_when_nothing_listens(
    pytester: pytest.Pytester, silent_socket: Path
) -> None:
    result = run_the_legs(pytester)
    outcomes = result.parseoutcomes()
    assert outcomes.get("errors") == 2
    assert "skipped" not in outcomes
    assert "passed" not in outcomes

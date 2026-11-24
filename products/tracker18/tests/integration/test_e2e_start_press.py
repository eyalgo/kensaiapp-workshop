"""Integration tests of the start press as a run reports it (layer 2), through pytest's own
`pytester`, in this process.

Checks SRS NFR-11 (the end-to-end run drives each of the three browsers) and acceptance criterion
AC-2 (the suite's end-to-end layer). NFDR QC-82 (a leg that cannot start errors, never skips) is
the rule: a leg whose first pointer press misses on every launch ends as an error of each of its
tests, names the missed press, the launches and the release, and prints no release line, and a leg
that starts after a miss prints the count of launches it took. Each case plants a session
`browser` fixture that calls the real `drive_webkit` with a checked mock of the WebKit adapter,
whose sessions have their presses scripted, a checked mock of the clock, and the real release
lines. The count is read only from the release line and the failure line.
"""

from __future__ import annotations

import re
from pathlib import Path

import pytest

from tests.e2e.failures import WebKitNotInstalled
from tests.e2e.releases import launch_count
from tests.e2e.starting import LAUNCH_LIMIT

PLUGIN_ARGUMENTS = ("-p", "tests.e2e.releases", "-p", "no:cacheprovider")
RELEASE = "27.2 (playwright 1.65.2)"
MISS = "session_that(False)"
REACH = "session_that(True)"
BROWSERS_FOLDER = "/scratch/browsers"
NOT_INSTALLED = f"WebKitNotInstalled(Path({BROWSERS_FOLDER!r}), False)"
LIBRARY_ERROR = "BrowserDidNotStart('WebKit', 'the library said no')"
A_COUNT = re.compile(r"\b\d+ launch(?:es)?\b")
CONFTEST = """
import itertools
from pathlib import Path
from unittest.mock import create_autospec

import pytest

from tests.e2e.failures import BrowserDidNotStart, WebKitNotInstalled
from tests.e2e.legs import drive_webkit
from tests.e2e.pages import BrowserSession
from tests.e2e.releases import RELEASE_LINES_KEY, ReleaseLines
from tests.e2e.tracker_ports import TrackerPorts
from tests.e2e.waiting import WAIT_BOUND_SECONDS, Clock
from tests.e2e.webkit import WebKit


def session_that(reaches):
    session = create_autospec(BrowserSession, spec_set=True, instance=True)
    session.start_press_reached.return_value = reaches
    session.release.return_value = "27.2 (playwright 1.65.2)"
    return session


@pytest.fixture(scope="session")
def browser(request):
    webkit = create_autospec(WebKit, spec_set=True, instance=True)
    webkit.start.side_effect = [__OUTCOMES__]
    clock = create_autospec(Clock, spec_set=True, instance=True)
    readings = itertools.count(0, WAIT_BOUND_SECONDS + 1)
    clock.reading.side_effect = lambda: float(next(readings))
    releases = request.config.stash.setdefault(RELEASE_LINES_KEY, ReleaseLines())
    starting = drive_webkit(
        webkit=webkit,
        releases=releases,
        tracker_port=1,
        tracker_ports=TrackerPorts(),
        clock=clock,
    )
    with starting as driven:
        yield driven
"""
TESTS = """
from tests.e2e.targets import css


def test_looks_at_the_page(browser):
    browser.address()


def test_clicks_a_button(browser):
    browser.click_to_load(css("button"))
"""


def run_with(pytester: pytest.Pytester, *outcomes: str, options: tuple[str, ...] = ()):
    """Run the planted tests over a `browser` fixture whose launches end as the outcomes say."""
    pytester.makeconftest(CONFTEST.replace("__OUTCOMES__", ", ".join(outcomes)))
    pytester.makepyfile(test_planted=TESTS)
    return pytester.runpytest_inprocess(*PLUGIN_ARGUMENTS, *options)


def error_reports(result: pytest.RunResult) -> list[str]:
    output = result.stdout.str()
    return [
        section.split(" short test summary info ")[0]
        for section in output.split(" ERROR at setup of ")[1:]
    ]


def release_lines(result: pytest.RunResult) -> list[str]:
    return [line for line in result.stdout.str().splitlines() if " release: " in line]


def test_a_press_missed_on_every_launch_errors_each_test_naming_the_fault_and_no_release_line(
    pytester: pytest.Pytester,
) -> None:
    result = run_with(pytester, *[MISS] * LAUNCH_LIMIT)
    result.assert_outcomes(errors=2)
    reports = error_reports(result)
    assert len(reports) == 2
    for report in reports:
        assert "its first pointer press missed the button it was aimed at" in report
        assert launch_count(LAUNCH_LIMIT) in report
        assert RELEASE in report
    assert release_lines(result) == []


def test_a_miss_then_a_reach_prints_two_launches_on_the_release_line(
    pytester: pytest.Pytester,
) -> None:
    result = run_with(pytester, MISS, REACH)
    result.assert_outcomes(passed=2)
    assert release_lines(result) == [f"WebKit release: {RELEASE}, {launch_count(2)}"]


def test_a_reach_on_the_first_launch_prints_one_launch_on_the_release_line(
    pytester: pytest.Pytester,
) -> None:
    result = run_with(pytester, REACH)
    result.assert_outcomes(passed=2)
    assert release_lines(result) == [f"WebKit release: {RELEASE}, {launch_count(1)}"]


def test_a_webkit_build_that_is_not_installed_fails_with_the_bases_words_and_no_count(
    pytester: pytest.Pytester,
) -> None:
    result = run_with(pytester, NOT_INSTALLED)
    result.assert_outcomes(errors=2)
    base = str(WebKitNotInstalled(Path(BROWSERS_FOLDER), False))
    for report in error_reports(result):
        assert base.splitlines()[0] in report
        assert "The run made" not in report
        assert not A_COUNT.search(report)
    assert release_lines(result) == []


def test_a_library_error_on_the_first_launch_fails_with_the_bases_words_its_message_and_no_count(
    pytester: pytest.Pytester,
) -> None:
    result = run_with(pytester, LIBRARY_ERROR)
    result.assert_outcomes(errors=2)
    for report in error_reports(result):
        assert "WebKit didn't start." in report
        assert "the library said no" in report
        assert "The run made" not in report
        assert not A_COUNT.search(report)
    assert release_lines(result) == []


def test_a_library_error_after_a_miss_fails_with_the_bases_words_its_message_and_the_count(
    pytester: pytest.Pytester,
) -> None:
    result = run_with(pytester, MISS, LIBRARY_ERROR)
    result.assert_outcomes(errors=2)
    for report in error_reports(result):
        assert "WebKit didn't start." in report
        assert "the library said no" in report
        assert f"The run made {launch_count(2)} of this browser" in report


def test_each_collected_id_is_reported_once_with_one_outcome_on_a_run_where_a_launch_missed(
    pytester: pytest.Pytester,
) -> None:
    result = run_with(pytester, MISS, REACH, options=("-v",))
    verdicts = re.findall(r"^(test_planted\.py::\S+) (\w+)", result.stdout.str(), re.MULTILINE)
    assert sorted(verdicts) == [
        ("test_planted.py::test_clicks_a_button", "PASSED"),
        ("test_planted.py::test_looks_at_the_page", "PASSED"),
    ]

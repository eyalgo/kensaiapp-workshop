"""Integration tests of the release lines in a run's output (layer 2), through pytest's own
`pytester`, in this process.

Checks SRS NFR-11 (the end-to-end run drives each of the three browsers) and acceptance criterion
AC-2 (the suite's end-to-end layer). NFDR QC-74 (the harness is replaceable behind its own seams)
is the rule: a browser whose session started has its release line, ending in the number of
launches it took, in the run's terminal summary, whether its test then passed or failed, once however many tests drove it, and a run that drove
none of a browser prints no line for it.

Each case runs a small test file in a run of its own, loaded with the release plugin alone, so the
output is the output of that run and no other.
"""

from __future__ import annotations

import pytest

PLUGIN_ARGUMENTS = ("-p", "tests.e2e.releases", "-p", "no:cacheprovider")
RECORD_FIREFOX = """
def test_drives_firefox(release_lines):
    release_lines.record("Firefox", "144.0", 1)
"""


def lines_of(result: pytest.RunResult) -> list[str]:
    return result.stdout.str().splitlines()


def test_a_recorded_browser_gets_its_line_in_the_run_output(pytester):
    pytester.makepyfile(RECORD_FIREFOX)
    result = pytester.runpytest_inprocess(*PLUGIN_ARGUMENTS)
    assert "Firefox release: 144.0, 1 launch" in lines_of(result)


def test_two_tests_recording_one_browser_give_one_line(pytester):
    pytester.makepyfile(
        """
        def test_first(release_lines):
            release_lines.record("Firefox", "144.0", 1)

        def test_second(release_lines):
            release_lines.record("Firefox", "144.0", 1)
        """
    )
    result = pytester.runpytest_inprocess(*PLUGIN_ARGUMENTS)
    assert lines_of(result).count("Firefox release: 144.0, 1 launch") == 1


def test_a_failing_test_that_recorded_a_browser_still_gives_its_line(pytester):
    pytester.makepyfile(
        """
        def test_fails_after_recording(release_lines):
            release_lines.record("Firefox", "144.0", 1)
            assert False
        """
    )
    result = pytester.runpytest_inprocess(*PLUGIN_ARGUMENTS)
    result.assert_outcomes(failed=1)
    assert "Firefox release: 144.0, 1 launch" in lines_of(result)


def test_a_run_that_records_no_chrome_gives_no_chrome_line(pytester):
    pytester.makepyfile(RECORD_FIREFOX)
    result = pytester.runpytest_inprocess(*PLUGIN_ARGUMENTS)
    assert not [line for line in lines_of(result) if "Chrome release:" in line]


def test_a_second_in_process_run_starts_with_no_lines(pytester):
    pytester.makepyfile(RECORD_FIREFOX)
    first = pytester.runpytest_inprocess(*PLUGIN_ARGUMENTS)
    assert "Firefox release: 144.0, 1 launch" in lines_of(first)
    pytester.makepyfile(
        """
        def test_records_nothing(release_lines):
            assert release_lines.lines() == []
        """
    )
    second = pytester.runpytest_inprocess(*PLUGIN_ARGUMENTS)
    assert not [line for line in lines_of(second) if " release: " in line]


def test_a_run_of_all_three_legs_prints_a_line_for_each_and_the_webkit_line_names_its_playwright_release(
    pytester,
):
    pytester.makepyfile(
        """
        from tests.e2e.releases import release_with_library

        def test_drives_every_leg(release_lines):
            release_lines.record("Chrome", "142.0.7444.59", 1)
            release_lines.record("Firefox", "144.0", 1)
            release_lines.record(
                "WebKit", release_with_library("27.2", "playwright", "1.65.2"), 2
            )
        """
    )
    result = pytester.runpytest_inprocess(*PLUGIN_ARGUMENTS)
    lines = lines_of(result)
    assert [line for line in lines if " release: " in line] == [
        "Chrome release: 142.0.7444.59, 1 launch",
        "Firefox release: 144.0, 1 launch",
        "WebKit release: 27.2 (playwright 1.65.2), 2 launches",
    ]
    webkit_line = next(line for line in lines if line.startswith("WebKit"))
    assert webkit_line.index("(playwright 1.65.2)") < webkit_line.index("2 launches")

"""Unit tests of the release lines the end-to-end run prints (layer 1).

Checks SRS NFR-11 (the end-to-end run drives each of the three browsers) and acceptance criterion
AC-2 (the suite's end-to-end layer). NFDR QC-74 (the harness is replaceable behind its own seams)
is the rule: each browser whose session started gets one line, `<Browser> release: <version>,
<count>`, in the order the legs run, with the version the driver reported, unchanged, and the
number of launches it took to start it. WebKit's version
carries the library that drove it and that library's release in brackets.
"""

from __future__ import annotations

from tests.e2e.releases import ReleaseLines, launch_count, release_with_library


def test_one_line_per_recorded_browser_in_leg_order_each_ending_in_its_count():
    releases = ReleaseLines()
    releases.record("WebKit", release_with_library("27.2", "playwright", "1.65.2"), 2)
    releases.record("Chrome", "142.0.7444.59", 1)
    releases.record("Firefox", "144.0", 3)
    assert releases.lines() == [
        "Chrome release: 142.0.7444.59, 1 launch",
        "Firefox release: 144.0, 3 launches",
        "WebKit release: 27.2 (playwright 1.65.2), 2 launches",
    ]


def test_a_second_record_for_a_browser_keeps_the_first_version_and_the_first_count():
    releases = ReleaseLines()
    releases.record("Firefox", "144.0", 2)
    releases.record("Firefox", "145.0", 1)
    assert releases.lines() == ["Firefox release: 144.0, 2 launches"]


def test_an_unrecorded_browser_gets_no_line():
    assert ReleaseLines().lines() == []
    releases = ReleaseLines()
    releases.record("Firefox", "144.0", 1)
    assert not [line for line in releases.lines() if line.startswith("Chrome")]


def test_a_browser_outside_the_three_legs_still_gets_its_line_after_them():
    releases = ReleaseLines()
    releases.record("Opera", "1.0", 1)
    releases.record("WebKit", "27.2", 1)
    assert releases.lines() == ["WebKit release: 27.2, 1 launch", "Opera release: 1.0, 1 launch"]


def test_webkits_count_stands_after_its_bracket_and_never_inside_it():
    releases = ReleaseLines()
    releases.record("WebKit", release_with_library("27.2", "playwright", "1.65.2"), 2)
    assert releases.lines() == ["WebKit release: 27.2 (playwright 1.65.2), 2 launches"]


def test_no_line_holds_retried_again_flaky_or_unreliable():
    for launches in (1, 2):
        releases = ReleaseLines()
        releases.record("WebKit", release_with_library("27.2", "playwright", "1.65.2"), launches)
        for word in ("retried", "again", "flaky", "unreliable"):
            assert word not in releases.lines()[0]


def test_a_release_with_its_library_reads_version_then_library_and_release_in_brackets():
    assert release_with_library("27.2", "playwright", "1.65.2") == "27.2 (playwright 1.65.2)"


def test_launch_count_writes_one_launch_and_several_launches_in_change_texts_words():
    assert launch_count(1) == "1 launch"
    assert launch_count(2) == "2 launches"
    assert launch_count(5) == "5 launches"


def test_launch_count_never_says_why_a_launch_was_repeated():
    for launches in (1, 2, 5):
        for word in ("retried", "again", "flaky", "unreliable"):
            assert word not in launch_count(launches)

"""Unit tests of the release lines the end-to-end run prints (layer 1).

Checks SRS NFR-11 (the end-to-end run drives each of the three browsers) and acceptance criterion
AC-2 (the suite's end-to-end layer). NFDR QC-74 (the harness is replaceable behind its own seams)
is the rule: each browser whose session started gets one line, `<Browser> release: <version>`,
in the order the legs run, with the version the driver reported, unchanged.
"""

from __future__ import annotations

from tests.e2e.releases import ReleaseLines


def test_one_line_per_recorded_browser_in_leg_order_with_the_version_unchanged():
    releases = ReleaseLines()
    releases.record("Safari", "26.1 (21622.2.11.11.9)")
    releases.record("Chrome", "142.0.7444.59")
    releases.record("Firefox", "144.0")
    assert releases.lines() == [
        "Chrome release: 142.0.7444.59",
        "Firefox release: 144.0",
        "Safari release: 26.1 (21622.2.11.11.9)",
    ]


def test_a_second_record_for_a_browser_changes_nothing():
    releases = ReleaseLines()
    releases.record("Firefox", "144.0")
    releases.record("Firefox", "145.0")
    assert releases.lines() == ["Firefox release: 144.0"]


def test_an_unrecorded_browser_gets_no_line():
    assert ReleaseLines().lines() == []
    releases = ReleaseLines()
    releases.record("Firefox", "144.0")
    assert not [line for line in releases.lines() if line.startswith("Chrome")]


def test_a_browser_outside_the_three_legs_still_gets_its_line_after_them():
    releases = ReleaseLines()
    releases.record("Opera", "1.0")
    releases.record("Safari", "26.1")
    assert releases.lines() == ["Safari release: 26.1", "Opera release: 1.0"]

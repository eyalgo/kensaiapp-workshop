"""Integration test of the real clock the end-to-end waits read (layer 2).

Checks SRS NFR-11 (the end-to-end run drives each of the three browsers) and acceptance criterion
AC-2 (the suite's end-to-end layer). NFDR QC-74 (the harness is replaceable behind its own seams)
and QC-48 (no test's pass depends on how long something took) are the rules: the test reads the
real clock, which is what the adapter's bodies are, and asserts only that it has moved on by at
least the pause it slept, never how far it moved.
"""

from __future__ import annotations

from tests.e2e.waiting import Clock

SHORT_PAUSE_SECONDS = 0.01


def test_the_real_clock_has_moved_on_after_a_short_sleep():
    clock = Clock()
    before = clock.reading()
    clock.sleep(SHORT_PAUSE_SECONDS)
    assert clock.reading() >= before + SHORT_PAUSE_SECONDS

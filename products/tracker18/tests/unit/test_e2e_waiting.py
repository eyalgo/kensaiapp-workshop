"""Unit tests of the one bounded wait every leg's steps go through (layer 1).

Checks SRS NFR-11 (the end-to-end run drives each of the three browsers) and acceptance criterion
AC-2 (the suite's end-to-end layer). NFDR QC-74 (the harness is replaceable behind its own seams)
and QC-48 (no test's pass depends on how long something took) are the rules: the loop reads the
time from a clock handed in, here a checked mock whose readings the test sets, so no test waits
and none reads a real clock.
"""

from __future__ import annotations

from unittest.mock import create_autospec

import pytest

from tests.e2e.failures import NotOnPage, WaitedPastBound
from tests.e2e.waiting import WAIT_BOUND_SECONDS, WAIT_POLL_SECONDS, Clock, wait_until

EXPECTED = "a new page to replace this one and load completely"


def clock_reading(*times: float):
    """A checked mock of the clock whose `reading` answers each time given, in turn, then the last."""
    clock = create_autospec(Clock, spec_set=True, instance=True)
    clock.reading.side_effect = list(times) + [times[-1]] * 100
    return clock


class Tries:
    """A condition that answers each outcome given in turn, and counts the tries made."""

    def __init__(self, *outcomes: bool | Exception) -> None:
        self._outcomes = list(outcomes)
        self.made = 0

    def __call__(self) -> bool:
        outcome = self._outcomes[min(self.made, len(self._outcomes) - 1)]
        self.made += 1
        if isinstance(outcome, Exception):
            raise outcome
        return outcome


def test_the_bound_is_15_seconds_and_a_poll_is_a_fraction_of_one():
    assert WAIT_BOUND_SECONDS == 15
    assert 0 < WAIT_POLL_SECONDS < 1


def test_wait_until_returns_without_pausing_when_the_condition_is_true_at_once():
    clock = clock_reading(0.0)
    tries = Tries(True)
    wait_until(tries, EXPECTED, clock=clock)
    assert tries.made == 1
    clock.sleep.assert_not_called()


def test_wait_until_pauses_the_poll_interval_between_tries_until_the_condition_turns_true():
    clock = clock_reading(0.0)
    tries = Tries(False, False, True)
    wait_until(tries, EXPECTED, clock=clock)
    assert tries.made == 3
    assert [call.args for call in clock.sleep.call_args_list] == [(WAIT_POLL_SECONDS,)] * 2


def test_wait_until_raises_waited_past_bound_naming_expected_and_the_bound_once_now_has_passed_it():
    clock = clock_reading(0.0, WAIT_BOUND_SECONDS + 1)
    with pytest.raises(WaitedPastBound) as raised:
        wait_until(Tries(False), EXPECTED, clock=clock)
    assert raised.value.expected == EXPECTED
    assert raised.value.seconds == WAIT_BOUND_SECONDS
    assert str(raised.value) == (
        f"This step waited 15 seconds for {EXPECTED}. When the wait ended, that still wasn't true."
    )


def test_wait_until_makes_a_try_before_it_judges_the_bound():
    past = WAIT_BOUND_SECONDS + 100
    already_true = Tries(True)
    wait_until(already_true, EXPECTED, clock=clock_reading(0.0, past))
    assert already_true.made == 1
    never_true = Tries(False)
    with pytest.raises(WaitedPastBound):
        wait_until(never_true, EXPECTED, clock=clock_reading(0.0, past))
    assert never_true.made == 1


def test_wait_until_does_not_judge_the_bound_passed_at_exactly_the_bound():
    clock = clock_reading(0.0, WAIT_BOUND_SECONDS, WAIT_BOUND_SECONDS + 0.1)
    never_true = Tries(False)
    with pytest.raises(WaitedPastBound):
        wait_until(never_true, EXPECTED, clock=clock)
    assert never_true.made == 2
    clock.sleep.assert_called_once_with(WAIT_POLL_SECONDS)


def test_wait_until_reads_the_deadline_from_the_clock_once_before_the_first_try():
    clock = clock_reading(100.0, 100.0 + WAIT_BOUND_SECONDS + 1)
    never_true = Tries(False)
    with pytest.raises(WaitedPastBound):
        wait_until(never_true, EXPECTED, clock=clock)
    assert never_true.made == 1


def test_a_not_on_page_from_the_condition_counts_as_not_yet():
    clock = clock_reading(0.0)
    tries = Tries(NotOnPage("element that the selector 'li' finds", 0), NotOnPage("x", 2), True)
    wait_until(tries, EXPECTED, clock=clock)
    assert tries.made == 3
    assert clock.sleep.call_count == 2


def test_a_not_on_page_that_lasts_past_the_bound_is_a_waited_past_bound():
    clock = clock_reading(0.0, WAIT_BOUND_SECONDS + 1)
    with pytest.raises(WaitedPastBound):
        wait_until(Tries(NotOnPage("x", 0)), EXPECTED, clock=clock)


def test_any_other_error_from_the_condition_propagates_on_the_try_that_raised_it():
    clock = clock_reading(0.0)
    tries = Tries(False, ValueError("the page broke"))
    with pytest.raises(ValueError, match="the page broke"):
        wait_until(tries, EXPECTED, clock=clock)
    assert tries.made == 2
    assert clock.sleep.call_count == 1

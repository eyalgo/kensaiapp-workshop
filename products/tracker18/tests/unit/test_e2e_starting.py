"""Unit tests of the start press and the relaunch (layer 1), with checked mocks of the sessions.

Checks SRS NFR-11 (the end-to-end run drives each of the three browsers) and acceptance criterion
AC-2 (the suite's end-to-end layer). NFDR QC-82 (a leg that cannot start errors, never skips) is
the rule: a browser is launched until its first pointer press reaches the bare page's button, up to
one fixed number of launches, and a leg that never gets a press through fails once and names the
fault. Every session and the clock are checked mocks handed in, so no browser starts and no time
passes.
"""

from __future__ import annotations

import itertools
from collections.abc import Callable
from unittest.mock import call, create_autospec

import pytest

from tests.e2e.failures import (
    BrowserDidNotStart,
    LaunchFailedAfterMiss,
    StartPressMissed,
    WaitedPastBound,
)
from tests.e2e.pages import START_BUTTON, BrowserSession
from tests.e2e.starting import LAUNCH_LIMIT, Started, start_pressed
from tests.e2e.waiting import WAIT_BOUND_SECONDS, Clock

RELEASE = "27.2 (playwright 1.65.2)"


def clock_past_the_bound() -> Clock:
    """A checked mock of `Clock` whose readings step past the bound on every wait."""
    clock = create_autospec(Clock, spec_set=True, instance=True)
    readings = itertools.count(0, WAIT_BOUND_SECONDS + 1)
    clock.reading.side_effect = lambda: float(next(readings))
    return clock


def session_reaching(reached: bool, release: str = RELEASE) -> BrowserSession:
    session = create_autospec(BrowserSession, spec_set=True, instance=True)
    session.start_press_reached.return_value = reached
    session.release.return_value = release
    return session


def launching(*outcomes: BrowserSession | Exception) -> Callable[[], BrowserSession]:
    """A `launch` that hands out each outcome in turn: a session, or an error it raises."""
    remaining = iter(outcomes)

    def launch() -> BrowserSession:
        outcome = next(remaining)
        if isinstance(outcome, Exception):
            raise outcome
        return outcome

    return launch


def test_a_press_reaching_on_the_first_launch_gives_one_launch_and_leaves_the_session_open():
    session = session_reaching(True)
    started = start_pressed(launching(session), browser="WebKit", clock=clock_past_the_bound())
    assert isinstance(started, Started)
    assert started.session is session
    assert started.launches == 1
    assert session.mock_calls == [
        call.hold_bare_page(),
        call.click(START_BUTTON),
        call.start_press_reached(),
    ]


def test_a_miss_then_a_reach_gives_two_launches_and_closes_the_first_session_before_the_second():
    events: list[str] = []
    first = session_reaching(False)
    first.close.side_effect = lambda: events.append("first closed")
    second = session_reaching(True)
    outcomes = iter([first, second])

    def launch() -> BrowserSession:
        events.append("launched")
        return next(outcomes)

    started = start_pressed(launch, browser="WebKit", clock=clock_past_the_bound())
    assert started.session is second
    assert started.launches == 2
    assert events == ["launched", "first closed", "launched"]
    second.close.assert_not_called()


def test_a_miss_on_every_launch_raises_start_press_missed_at_the_limit_with_every_session_closed():
    sessions = [session_reaching(False, release=f"27.{n}") for n in range(LAUNCH_LIMIT)]
    launch = launching(*sessions)
    with pytest.raises(StartPressMissed) as raised:
        start_pressed(launch, browser="WebKit", clock=clock_past_the_bound())
    assert raised.value.launches == LAUNCH_LIMIT
    assert raised.value.release == f"27.{LAUNCH_LIMIT - 1}"
    assert raised.value.browser == "WebKit"
    for session in sessions:
        session.close.assert_called_once_with()


def test_a_wait_past_the_bound_from_the_click_is_a_miss():
    first = session_reaching(True)
    first.click.side_effect = WaitedPastBound("the button to be ready", WAIT_BOUND_SECONDS)
    second = session_reaching(True)
    started = start_pressed(
        launching(first, second), browser="WebKit", clock=clock_past_the_bound()
    )
    assert started.session is second
    assert started.launches == 2
    first.close.assert_called_once_with()


def test_a_leg_did_not_start_from_the_first_launch_propagates_as_the_same_object_with_no_count():
    error = BrowserDidNotStart("WebKit", "no")
    with pytest.raises(BrowserDidNotStart) as raised:
        start_pressed(launching(error), browser="WebKit", clock=clock_past_the_bound())
    assert raised.value is error


def test_a_browser_not_starting_after_a_miss_is_wrapped_with_the_count_and_the_miss_is_closed():
    first = session_reaching(False)
    error = BrowserDidNotStart("WebKit", "no")
    with pytest.raises(LaunchFailedAfterMiss) as raised:
        start_pressed(launching(first, error), browser="WebKit", clock=clock_past_the_bound())
    assert raised.value.error is error
    assert raised.value.launches == 2
    assert raised.value.__cause__ is error
    first.close.assert_called_once_with()


def test_a_failure_after_two_misses_carries_three_launches():
    error = BrowserDidNotStart("WebKit", "no")
    launch = launching(session_reaching(False), session_reaching(False), error)
    with pytest.raises(LaunchFailedAfterMiss) as raised:
        start_pressed(launch, browser="WebKit", clock=clock_past_the_bound())
    assert raised.value.error is error
    assert raised.value.launches == 3


def test_a_wait_past_the_bound_from_hold_bare_page_is_no_miss_and_closes_the_session():
    session = session_reaching(True)
    error = WaitedPastBound("the bare page to be written", WAIT_BOUND_SECONDS)
    session.hold_bare_page.side_effect = error
    launch = launching(session, session_reaching(True))
    with pytest.raises(WaitedPastBound) as raised:
        start_pressed(launch, browser="WebKit", clock=clock_past_the_bound())
    assert raised.value is error
    session.close.assert_called_once_with()


def test_an_error_from_hold_bare_page_closes_that_session_and_propagates_unchanged():
    session = session_reaching(True)
    error = RuntimeError("the page is gone")
    session.hold_bare_page.side_effect = error
    with pytest.raises(RuntimeError) as raised:
        start_pressed(launching(session), browser="WebKit", clock=clock_past_the_bound())
    assert raised.value is error
    session.close.assert_called_once_with()


def test_a_click_or_wait_error_that_is_no_miss_closes_the_session_and_propagates_unchanged():
    clicking = session_reaching(True)
    waiting = session_reaching(True)
    click_error = RuntimeError("the click broke")
    wait_error = RuntimeError("the read broke")
    clicking.click.side_effect = click_error
    waiting.start_press_reached.side_effect = wait_error
    for session, error in ((clicking, click_error), (waiting, wait_error)):
        launch = launching(session, session_reaching(True))
        with pytest.raises(RuntimeError) as raised:
            start_pressed(launch, browser="WebKit", clock=clock_past_the_bound())
        assert raised.value is error
        session.close.assert_called_once_with()


def test_the_launch_limit_is_an_int_of_at_least_one():
    assert isinstance(LAUNCH_LIMIT, int)
    assert LAUNCH_LIMIT >= 1


def test_browser_reaches_only_the_failure():
    failures = []
    calls = []
    for browser in ("Chrome", "WebKit"):
        sessions = [session_reaching(False) for _ in range(LAUNCH_LIMIT)]
        with pytest.raises(StartPressMissed) as raised:
            start_pressed(launching(*sessions), browser=browser, clock=clock_past_the_bound())
        failures.append(raised.value)
        calls.append([session.mock_calls for session in sessions])
    assert calls[0] == calls[1]
    assert failures[0].launches == failures[1].launches
    assert str(failures[0]).replace("Chrome", "X") == str(failures[1]).replace("WebKit", "X")

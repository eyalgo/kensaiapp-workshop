"""The start press: a leg's browser is launched until its first pointer press reaches a button.

Serves SRS NFR-11 and acceptance criterion AC-2. NFDR QC-82 has a leg that cannot start error
instead of skip, and a browser whose first pointer press misses the page is such a leg: on some
runs the press lands on the document and no step after it can work. So each leg starts through
`start_pressed`: the browser holds a bare page with one button, the library's pointer press is
aimed at it, and the press has reached the button when the page says so within the one bound.
When it has not, the session is closed and the browser is launched again, up to `LAUNCH_LIMIT`
launches, the one fixed number for every leg, run and machine. A leg whose press misses on every
launch fails once, naming the fault and the release it drove.

Nothing here waits, steps or limits differently by browser: `browser` names the leg in a failure
and decides nothing else. A launch that fails in a way the harness already names propagates as it
is, with the count added only when an earlier launch missed.
"""

from __future__ import annotations

from collections.abc import Callable
from dataclasses import dataclass

from tests.e2e.failures import (
    LaunchFailedAfterMiss,
    LegDidNotStart,
    StartPressMissed,
    WaitedPastBound,
)
from tests.e2e.pages import START_BUTTON, BrowserSession
from tests.e2e.waiting import Clock, wait_until

LAUNCH_LIMIT = 5
_PRESS_REACHED = "the first pointer press to reach the button of the bare page"


@dataclass(frozen=True)
class Started:
    """A session whose start press reached its button, and the launches it took."""

    session: BrowserSession
    launches: int


def start_pressed(launch: Callable[[], BrowserSession], *, browser: str, clock: Clock) -> Started:
    """Launch the browser until its start press reaches the button, and give the open session.

    A `LegDidNotStart` from `launch` propagates as it is while no launch has missed, and gains the
    count once one has. Any other error closes the session and propagates unchanged. After
    `LAUNCH_LIMIT` misses the failure names the release the last launch reported.
    """
    release = ""
    missed = False
    for launches in range(1, LAUNCH_LIMIT + 1):
        try:
            session = launch()
        except LegDidNotStart as error:
            if missed:
                raise LaunchFailedAfterMiss(error, launches) from error
            raise
        reached = False
        try:
            reached = _press_reaches(session, clock)
            if reached:
                return Started(session, launches)
            release = session.release()
        finally:
            if not reached:
                session.close()
        missed = True
    raise StartPressMissed(browser, LAUNCH_LIMIT, release)


def _press_reaches(session: BrowserSession, clock: Clock) -> bool:
    """Hold the bare page, press its button, and say whether the button received the press."""
    session.hold_bare_page()
    try:
        session.click(START_BUTTON)
        wait_until(session.start_press_reached, _PRESS_REACHED, clock=clock)
    except WaitedPastBound:
        return False
    return True

"""The one bound, the one wait loop and the clock the loop reads.

Serves SRS NFR-11 and acceptance criterion AC-2. NFDR QC-74 keeps the harness behind its own
seams, and QC-48 has no assertion compare an elapsed time. Every wait of a driven browser, in
every leg, goes through `wait_until` with the one bound, so no step waits longer in one browser
than in another. The time is read from a clock handed in: `Clock` is a plain class, the port by
its methods and the adapter by its bodies, and a test hands the loop a checked mock of it.
"""

from __future__ import annotations

import time
from collections.abc import Callable

from tests.e2e.failures import NotOnPage, WaitedPastBound

WAIT_BOUND_SECONDS = 15
WAIT_POLL_SECONDS = 0.1


class Clock:
    """The time and a pause. The bodies are the real clock; a test hands in a mock of the class."""

    def reading(self) -> float:
        """A monotonic reading, in seconds."""
        return time.monotonic()

    def sleep(self, seconds: float) -> None:
        """Pause for the seconds given."""
        time.sleep(seconds)


def wait_until(condition: Callable[[], bool], expected: str, *, clock: Clock) -> None:
    """Try the condition until it is true or the clock has passed the bound.

    A try is made before the bound is judged, so a condition already true never waits. A
    `NotOnPage` from the condition counts as not yet. Any other error propagates. Raises
    `WaitedPastBound`, naming what was waited for, once the bound has passed with the condition
    still not true.
    """
    deadline = clock.reading() + WAIT_BOUND_SECONDS
    while True:
        try:
            if condition():
                return
        except NotOnPage:
            pass
        if clock.reading() > deadline:
            raise WaitedPastBound(expected, WAIT_BOUND_SECONDS)
        clock.sleep(WAIT_POLL_SECONDS)

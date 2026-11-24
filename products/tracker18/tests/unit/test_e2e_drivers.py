"""Unit tests of the Selenium adapter's session (layer 1), with a stand-in for the driver.

Checks SRS NFR-11 (the end-to-end run drives each of the three browsers) and acceptance criterion
AC-2 (the suite's end-to-end layer). NFDR QC-74 (the harness is replaceable behind its own seams)
and QC-89 (every click is a library pointer press) are the rules: the bare page and the start
press each run the port's shared script in the page, and a click is the element's own click with
no argument. The driver is handed in, so no browser starts and no library call is made. The driver
is a hand-written stand-in for a running browser's session, as the WebKit adapter's tests hand
theirs: only `tests/e2e/` may import Selenium (NFDR QC-74 and QC-19, as the Selenium import walk
holds them), so no checked mock can be built from its driver class here. The stand-in has only the
methods the session calls, so a call to any other method, or with an argument its method does not
take, fails the test.
"""

from __future__ import annotations

from tests.e2e.drivers import Session
from tests.e2e.pages import BARE_PAGE_SCRIPT, START_PRESS_SCRIPT
from tests.e2e.targets import css


class FakeElement:
    """One element the driver finds; it records each click with what the click was given."""

    def __init__(self) -> None:
        self.clicks: list[tuple[tuple[object, ...], dict[str, object]]] = []

    def click(self, *arguments: object, **options: object) -> None:
        self.clicks.append((arguments, options))


class FakeDriver:
    """A WebDriver session's stand-in: it records each script it runs and answers as seeded."""

    def __init__(
        self, answers: list[object] | None = None, elements: list[FakeElement] | None = None
    ) -> None:
        self.answers = list(answers or [])
        self.elements = list(elements or [])
        self.scripts: list[tuple[str, tuple[object, ...]]] = []
        self.timeouts: list[float] = []

    def set_page_load_timeout(self, seconds: float) -> None:
        self.timeouts.append(seconds)

    def set_script_timeout(self, seconds: float) -> None:
        self.timeouts.append(seconds)

    def execute_script(self, script: str, *arguments: object) -> object:
        self.scripts.append((script, arguments))
        return self.answers.pop(0) if self.answers else None

    def find_elements(self, by: str, value: str) -> list[FakeElement]:
        return list(self.elements)


def test_hold_bare_page_runs_the_bare_page_script_in_the_page():
    driver = FakeDriver()
    Session(driver).hold_bare_page()
    assert driver.scripts == [(BARE_PAGE_SCRIPT, ())]


def test_start_press_reached_runs_the_press_script_and_answers_its_value_as_a_bool():
    driver = FakeDriver(answers=[True, False, None])
    session = Session(driver)
    answers = [session.start_press_reached() for _ in range(3)]
    assert answers == [True, False, False]
    assert all(isinstance(answer, bool) for answer in answers)
    assert driver.scripts == [(START_PRESS_SCRIPT, ())] * 3


def test_click_calls_the_elements_click_with_no_argument():
    element = FakeElement()
    driver = FakeDriver(elements=[element])
    Session(driver).click(css("#go"))
    assert element.clicks == [((), {})]
    assert driver.scripts == []

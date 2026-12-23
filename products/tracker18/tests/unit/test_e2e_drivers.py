"""Unit tests of the Selenium adapter's session (layer 1), with a stand-in for the driver.

Checks SRS NFR-11 (the end-to-end run drives each of the three browsers) and acceptance criterion
AC-2 (the suite's end-to-end layer). NFDR QC-74 (the harness is replaceable behind its own seams)
and QC-89 (every click is a library pointer press) are the rules: the bare page and the start
press each run the port's shared script in the page, and a click is the element's own click with
no argument. The driver is handed in, so no browser starts and no library call is made. The driver
is a hand-written stand-in for a running browser's session in the cases of the page and the
click, and a checked mock of Selenium's `WebDriver` in the cases of the answer page: the import
walk allows this module to import Selenium, besides `tests/e2e/` (NFDR QC-74 and QC-19). The
stand-in has only the methods the session calls, so a call to any other method, or with an
argument its method does not take, fails the test, and so does the checked mock.
"""

from __future__ import annotations

from unittest.mock import call, create_autospec

import pytest
from selenium.common.exceptions import WebDriverException
from selenium.webdriver.remote.webdriver import WebDriver

from tests.e2e.drivers import Session
from tests.e2e.pages import BARE_PAGE_SCRIPT, MARK_SCRIPT, READING_SCRIPT, START_PRESS_SCRIPT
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


ADDRESS = "http://127.0.0.1:41234/"
OLD_PAGE = [ADDRESS, 1000.5, True, True, True]
OLD_PAGE_TORN_DOWN = [ADDRESS, 1000.5, True, True, False]
ERROR_DOCUMENT = ["chrome-error://chromewebdata/", 1500.5, True, True, False]
BLANK_DOCUMENT = ["about:blank", 1500.5, True, True, False]
ANSWER_PAGE = [f"{ADDRESS}projects/1?created", 2000.5, True, True, False]
THIRD_DOCUMENT = [f"{ADDRESS}tasks/1?added", 3000.5, True, True, False]


def a_session(*answers):
    """A session over a checked mock of `WebDriver` whose scripts answer in the order given."""
    driver = create_autospec(WebDriver, spec_set=True, instance=True)
    driver.execute_script.side_effect = list(answers)
    return Session(driver), driver


def test_mark_document_runs_the_mark_script_with_the_mark():
    session, driver = a_session(OLD_PAGE)
    session.mark_document(3)
    assert driver.execute_script.call_args_list == [call(MARK_SCRIPT, 3)]


def test_document_replaced_runs_the_reading_script_with_the_mark():
    session, driver = a_session(OLD_PAGE, ANSWER_PAGE)
    session.mark_document(3)
    session.document_replaced(3)
    assert driver.execute_script.call_args_list[-1] == call(READING_SCRIPT, 3)


@pytest.mark.parametrize(
    "state",
    [ERROR_DOCUMENT, OLD_PAGE_TORN_DOWN, BLANK_DOCUMENT],
    ids=["error-document", "old-page-torn-down", "blank-document"],
)
def test_the_state_the_cause_names_is_not_the_answer_page(state):
    session, _ = a_session(OLD_PAGE, state, ANSWER_PAGE)
    session.mark_document(3)
    assert session.document_replaced(3) is False
    assert session.document_replaced(3) is True


def test_a_library_error_on_a_poll_is_not_yet_and_the_next_answer_page_is_true():
    session, _ = a_session(OLD_PAGE, WebDriverException("gone"), ANSWER_PAGE)
    session.mark_document(3)
    assert session.document_replaced(3) is False
    assert session.document_replaced(3) is True


def test_an_answer_that_is_not_a_reading_is_not_yet():
    session, _ = a_session(OLD_PAGE, None)
    session.mark_document(3)
    assert session.document_replaced(3) is False


def test_a_mark_other_than_the_last_one_handed_is_not_yet():
    session, _ = a_session(OLD_PAGE, ANSWER_PAGE)
    session.mark_document(3)
    assert session.document_replaced(4) is False


def test_a_marking_answer_that_is_not_a_reading_leaves_every_poll_for_that_mark_false():
    session, _ = a_session(None, ANSWER_PAGE, ANSWER_PAGE)
    session.mark_document(3)
    assert session.document_replaced(3) is False
    assert session.document_replaced(3) is False


def test_a_second_mark_is_not_satisfied_by_the_first_answer_page():
    session, _ = a_session(OLD_PAGE, ANSWER_PAGE, ANSWER_PAGE, ANSWER_PAGE, THIRD_DOCUMENT)
    session.mark_document(1)
    assert session.document_replaced(1) is True
    session.mark_document(2)
    assert session.document_replaced(2) is False
    assert session.document_replaced(2) is True


def test_a_library_error_while_marking_propagates():
    session, _ = a_session(WebDriverException("gone"))
    with pytest.raises(WebDriverException):
        session.mark_document(3)

"""Unit tests of the Selenium adapter's session (layer 1), with a checked mock of the driver.

Checks SRS NFR-11 (the end-to-end run drives each of the three browsers) and acceptance criterion
AC-2 (the suite's end-to-end layer). NFDR QC-74 (the harness is replaceable behind its own seams)
and QC-89 (every click is a library pointer press) are the rules: the bare page and the start
press each run the port's shared script in the page, and a click is the element's own click with
no argument. The driver is handed in, so no browser starts and no library call is made.
"""

from __future__ import annotations

from typing import Any
from unittest.mock import Mock, call

from tests.e2e.drivers import Session
from tests.e2e.pages import BARE_PAGE_SCRIPT, START_PRESS_SCRIPT
from tests.e2e.targets import css


def session_of(driver: Any) -> Session:
    return Session(driver)


def test_hold_bare_page_runs_the_bare_page_script_in_the_page():
    driver = Mock()
    session_of(driver).hold_bare_page()
    assert driver.execute_script.call_args_list == [call(BARE_PAGE_SCRIPT)]


def test_start_press_reached_runs_the_press_script_and_answers_its_value_as_a_bool():
    driver = Mock()
    driver.execute_script.side_effect = [True, False, None]
    session = session_of(driver)
    answers = [session.start_press_reached() for _ in range(3)]
    assert answers == [True, False, False]
    assert all(isinstance(answer, bool) for answer in answers)
    assert driver.execute_script.call_args_list == [call(START_PRESS_SCRIPT)] * 3


def test_click_calls_the_elements_click_with_no_argument():
    element = Mock()
    driver = Mock()
    driver.find_elements.return_value = [element]
    session_of(driver).click(css("#go"))
    element.click.assert_called_once_with()

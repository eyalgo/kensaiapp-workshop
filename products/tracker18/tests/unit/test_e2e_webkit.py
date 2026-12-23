"""Unit tests of the WebKit adapter (layer 1): the one module that drives headless WebKit.

Checks SRS NFR-11 (the end-to-end run drives each of the three browsers) and acceptance criterion
AC-2 (the suite's end-to-end layer). NFDR QC-74 (the harness is replaceable behind its own seams),
QC-76 (a leg never fetches what it lacks) and QC-82 (a leg that cannot start errors, never skips)
are the rules. Every case hands the adapter a hand-written stand-in for Playwright's entry point,
or, in the cases of the answer page, checked mocks of Playwright's own classes, so no real browser
starts, no real process runs and nothing is read from the machine. The six hand-written stand-ins
import nothing from Playwright. The import walk allows this module to import it, besides
`tests/e2e/webkit.py`, to build the checked mocks.
"""

from __future__ import annotations

from pathlib import Path
from typing import Any
from unittest.mock import create_autospec

import pytest
from playwright.sync_api import Browser, Page, Playwright
from playwright.sync_api import Error as PlaywrightError

from tests.e2e.failures import BrowserDidNotStart, NotOnPage, WaitedPastBound, WebKitNotInstalled
from tests.e2e.pages import (
    BARE_PAGE_SCRIPT,
    FILL_SCRIPT,
    MARK_SCRIPT,
    PROBE,
    READING_SCRIPT,
    START_PRESS_SCRIPT,
    BrowserSession,
    PageReport,
)
from tests.e2e.targets import css
from tests.e2e.waiting import WAIT_BOUND_SECONDS
from tests.e2e.webkit import (
    PLAYWRIGHT_DISTRIBUTION,
    WEBKIT,
    PlaywrightTimeout,
    WebKit,
    WebKitSession,
)

LIBRARY_RELEASE = "1.65.2"
BUILD_VERSION = "27.2"
EXECUTABLE = Path("/scratch/browsers/webkit-2388/pw_run.sh")
PROBE_VALUES = ["http://127.0.0.1:1/", 200, True]


class FakeLocator:
    """A locator whose count and whose evaluate error are scripted, and that records its calls."""

    def __init__(self, matches: int = 1, evaluate_error: Exception | None = None) -> None:
        self.matches = matches
        self.evaluate_error = evaluate_error
        self.calls: list[str] = []
        self.evaluated: list[tuple[str, tuple[Any, ...]]] = []
        self.clicked_with: list[tuple[tuple[Any, ...], dict[str, Any]]] = []

    def count(self) -> int:
        return self.matches

    def evaluate(self, function: str, *values: Any) -> Any:
        self.calls.append("evaluate")
        if self.evaluate_error is not None:
            raise self.evaluate_error
        self.evaluated.append((function, values))
        return None

    def fill(self, value: str) -> None:
        self.calls.append("fill")

    def click(self, *arguments: Any, **options: Any) -> None:
        self.calls.append("click")
        self.clicked_with.append((arguments, options))


class FakePage:
    def __init__(self, calls: list[str], response_status: int = 404) -> None:
        self._calls = calls
        self.the_locator = FakeLocator()
        self.answers: list[Any] = []
        self.selectors: list[str] = []
        self.opened: list[str] = []
        self.scripts: list[str] = []
        self.response_status = response_status
        self.subscriptions: list[str] = []
        self.default_timeout: float | None = None
        self.default_navigation_timeout: float | None = None

    def on(self, event: str, handler: Any) -> None:
        self.subscriptions.append(event)

    def set_default_timeout(self, milliseconds: float) -> None:
        self.default_timeout = milliseconds

    def set_default_navigation_timeout(self, milliseconds: float) -> None:
        self.default_navigation_timeout = milliseconds

    def goto(self, address: str) -> Any:
        self._calls.append("goto")
        self.opened.append(address)
        return type("Response", (), {"status": self.response_status})()

    def evaluate(self, script: str, *values: Any) -> Any:
        self._calls.append("evaluate")
        self.scripts.append(script)
        if self.answers:
            return self.answers.pop(0)
        return PROBE_VALUES

    def locator(self, selector: str) -> FakeLocator:
        self.selectors.append(selector)
        return self.the_locator


class FakeBrowser:
    def __init__(
        self,
        calls: list[str],
        close_error: Exception | None = None,
        new_page_error: Exception | None = None,
    ) -> None:
        self._calls = calls
        self._close_error = close_error
        self._new_page_error = new_page_error
        self.page = FakePage(calls)
        self.version = BUILD_VERSION
        self.closed = 0

    def new_page(self) -> FakePage:
        self._calls.append("new_page")
        if self._new_page_error is not None:
            raise self._new_page_error
        return self.page

    def close(self) -> None:
        self._calls.append("browser.close")
        self.closed += 1
        if self._close_error is not None:
            raise self._close_error


class FakeWebKitType:
    def __init__(
        self,
        calls: list[str],
        browser: FakeBrowser,
        executable: Path,
        launch_error: Exception | None,
    ) -> None:
        self._calls = calls
        self._browser = browser
        self._executable = executable
        self._launch_error = launch_error
        self.launches: list[dict[str, Any]] = []

    @property
    def executable_path(self) -> str:
        self._calls.append("executable_path")
        return str(self._executable)

    def launch(self, **options: Any) -> FakeBrowser:
        self._calls.append("launch")
        self.launches.append(options)
        if self._launch_error is not None:
            raise self._launch_error
        return self._browser


class FakeLibrary:
    def __init__(self, calls: list[str], webkit: FakeWebKitType) -> None:
        self._calls = calls
        self.webkit = webkit
        self.stopped = 0

    def stop(self) -> None:
        self._calls.append("stop")
        self.stopped += 1


class FakeEntryPoint:
    """What `start_playwright` is handed: a callable whose `start()` gives the library."""

    def __init__(
        self,
        *,
        executable: Path = EXECUTABLE,
        launch_error: Exception | None = None,
        start_error: Exception | None = None,
        close_error: Exception | None = None,
        new_page_error: Exception | None = None,
    ) -> None:
        self.calls: list[str] = []
        self._start_error = start_error
        self.browser = FakeBrowser(self.calls, close_error, new_page_error)
        self.webkit_type = FakeWebKitType(self.calls, self.browser, executable, launch_error)
        self.library = FakeLibrary(self.calls, self.webkit_type)

    def __call__(self) -> FakeEntryPoint:
        return self

    def start(self) -> FakeLibrary:
        self.calls.append("start")
        if self._start_error is not None:
            raise self._start_error
        return self.library


def webkit_with(
    entry: FakeEntryPoint, *, present: bool = True, browsers_path_set: bool = False
) -> tuple[WebKit, list[Path]]:
    checked: list[Path] = []

    def build_present(path: Path) -> bool:
        entry.calls.append("present")
        checked.append(path)
        return present

    adapter = WebKit(
        start_playwright=entry,
        build_present=build_present,
        library_release=LIBRARY_RELEASE,
        browsers_path_set=browsers_path_set,
    )
    return adapter, checked


def started(entry: FakeEntryPoint | None = None) -> tuple[WebKitSession, FakeEntryPoint]:
    entry = entry or FakeEntryPoint()
    adapter, _ = webkit_with(entry)
    return adapter.start(), entry


def test_the_launch_is_asked_for_a_headless_browser_explicitly():
    _, entry = started()
    assert entry.webkit_type.launches == [{"headless": True}]


def test_start_reaches_no_container_socket_or_way_across():
    _, entry = started()
    assert entry.calls == ["start", "executable_path", "present", "launch", "new_page"]


def test_the_session_is_a_browser_session_and_the_adapter_names_its_browser():
    session, _ = started()
    assert isinstance(session, BrowserSession)
    assert WEBKIT == "WebKit"
    assert PLAYWRIGHT_DISTRIBUTION == "playwright"


def test_open_hands_the_page_the_address_unchanged():
    session, entry = started()
    session.open("http://127.0.0.1:8080/a?b=c")
    assert entry.browser.page.opened == ["http://127.0.0.1:8080/a?b=c"]


def test_report_runs_the_probe_in_the_page_and_never_reads_the_navigation_response():
    session, entry = started()
    session.open("http://127.0.0.1:1/")
    report = session.report()
    (script,) = entry.browser.page.scripts
    assert script.lstrip().startswith("() =>")
    assert PROBE in script
    assert report == PageReport.from_probe(PROBE_VALUES)
    assert entry.browser.page.response_status == 404
    assert report.status == 200


def test_a_session_sets_both_default_timeouts_to_the_wait_bound_in_milliseconds():
    _, entry = started()
    assert entry.browser.page.default_timeout == WAIT_BOUND_SECONDS * 1000
    assert entry.browser.page.default_navigation_timeout == WAIT_BOUND_SECONDS * 1000


def test_a_session_subscribes_to_request_response_and_requestfailed_once_when_it_is_made():
    session, entry = started()
    assert sorted(entry.browser.page.subscriptions) == ["request", "requestfailed", "response"]
    session.open("http://127.0.0.1:1/")
    session.report()
    assert len(entry.browser.page.subscriptions) == 3


def test_the_release_is_the_builds_version_with_the_library_release_in_brackets():
    session, _ = started()
    assert session.release() == "27.2 (playwright 1.65.2)"


def test_close_closes_the_browser_and_stops_the_library():
    session, entry = started()
    session.close()
    assert entry.browser.closed == 1
    assert entry.library.stopped == 1
    assert entry.calls[-2:] == ["browser.close", "stop"]


def test_a_browser_close_that_raises_still_stops_the_library_and_raises_nothing():
    session, entry = started(FakeEntryPoint(close_error=OSError("the browser is gone")))
    session.close()
    assert entry.library.stopped == 1


def test_closing_twice_raises_nothing():
    session, entry = started()
    session.close()
    session.close()
    assert entry.library.stopped == 1


def test_an_absent_build_raises_not_installed_naming_the_browser_folder_and_launches_nothing():
    entry = FakeEntryPoint()
    adapter, checked = webkit_with(entry, present=False, browsers_path_set=True)
    with pytest.raises(WebKitNotInstalled) as raised:
        adapter.start()
    assert raised.value.folder == Path("/scratch/browsers")
    assert raised.value.browsers_path_set is True
    assert checked == [EXECUTABLE]
    assert entry.webkit_type.launches == []
    assert entry.library.stopped == 1


def test_an_absent_build_carries_the_flag_it_was_handed_when_the_setting_is_unset():
    adapter, _ = webkit_with(FakeEntryPoint(), present=False, browsers_path_set=False)
    with pytest.raises(WebKitNotInstalled) as raised:
        adapter.start()
    assert raised.value.browsers_path_set is False


def test_an_absent_build_whose_path_has_no_webkit_folder_names_the_executables_own_folder():
    entry = FakeEntryPoint(executable=Path("/elsewhere/bundle/pw_run.sh"))
    adapter, _ = webkit_with(entry, present=False)
    with pytest.raises(WebKitNotInstalled) as raised:
        adapter.start()
    assert raised.value.folder == Path("/elsewhere/bundle")


def test_the_browser_folder_is_found_by_the_webkit_prefix_not_by_a_fixed_depth():
    entry = FakeEntryPoint(executable=Path("/b/webkit-2251/deeper/still/pw_run.sh"))
    adapter, _ = webkit_with(entry, present=False)
    with pytest.raises(WebKitNotInstalled) as raised:
        adapter.start()
    assert raised.value.folder == Path("/b")


def test_a_launch_that_raises_becomes_a_browser_did_not_start_naming_webkit_and_the_library_is_stopped():
    error = OSError("launch failed\nin two lines")
    entry = FakeEntryPoint(launch_error=error)
    adapter, _ = webkit_with(entry)
    with pytest.raises(BrowserDidNotStart) as raised:
        adapter.start()
    assert "WebKit" in str(raised.value)
    assert str(raised.value).endswith(str(error))
    assert raised.value.__cause__ is error
    assert entry.library.stopped == 1


def test_a_page_that_does_not_open_after_the_launch_closes_the_browser_and_stops_the_library():
    """A start that fails once the build is up leaves no browser and no library running."""
    error = OSError("no page")
    entry = FakeEntryPoint(new_page_error=error)
    adapter, _ = webkit_with(entry)
    with pytest.raises(BrowserDidNotStart) as raised:
        adapter.start()
    assert "WebKit" in str(raised.value)
    assert raised.value.__cause__ is error
    assert entry.browser.closed == 1
    assert entry.library.stopped == 1


def test_a_library_that_does_not_start_becomes_a_browser_did_not_start():
    error = OSError("no driver process")
    adapter, _ = webkit_with(FakeEntryPoint(start_error=error))
    with pytest.raises(BrowserDidNotStart) as raised:
        adapter.start()
    assert "WebKit" in str(raised.value)
    assert raised.value.__cause__ is error


def test_an_error_that_is_not_a_start_error_reaches_the_caller_unchanged():
    """A bug is never turned into a browser failure: only the library's error and `OSError` are."""
    entry = FakeEntryPoint(launch_error=KeyError("a bug"))
    adapter, _ = webkit_with(entry)
    with pytest.raises(KeyError):
        adapter.start()
    assert entry.library.stopped == 1


def test_fill_evaluates_the_shared_fill_script_on_the_one_match_with_the_value():
    session, entry = started()
    locator = entry.browser.page.the_locator
    session.fill(css("#due"), "2026-12-01")
    assert entry.browser.page.selectors == ["#due"]
    assert len(locator.evaluated) == 1
    function, values = locator.evaluated[0]
    assert FILL_SCRIPT in function
    assert values == ("2026-12-01",)


def test_fill_with_the_empty_value_evaluates_the_script_with_the_empty_string():
    session, entry = started()
    locator = entry.browser.page.the_locator
    session.fill(css("#due"), "")
    assert locator.evaluated[0][1] == ("",)


def test_fill_never_calls_the_locators_fill_or_click():
    session, entry = started()
    locator = entry.browser.page.the_locator
    session.fill(css("#due"), "x")
    assert locator.calls == ["evaluate"]


@pytest.mark.parametrize("matches", [0, 2])
def test_fill_raises_not_on_page_on_zero_matches_and_on_two(matches: int):
    session, entry = started()
    locator = entry.browser.page.the_locator
    locator.matches = matches
    with pytest.raises(NotOnPage):
        session.fill(css("#due"), "x")
    assert locator.calls == []


def test_a_fill_that_times_out_raises_waited_past_bound():
    session, entry = started()
    entry.browser.page.the_locator.evaluate_error = PlaywrightTimeout("late")
    with pytest.raises(WaitedPastBound):
        session.fill(css("#due"), "x")


def test_hold_bare_page_evaluates_the_bare_page_script_in_the_page():
    session, entry = started()
    session.hold_bare_page()
    assert len(entry.browser.page.scripts) == 1
    function = entry.browser.page.scripts[0]
    assert BARE_PAGE_SCRIPT in function
    assert function.startswith("(value) => (function () {")


def test_start_press_reached_evaluates_the_press_script_and_answers_a_bool():
    session, entry = started()
    entry.browser.page.answers = [True, False]
    answers = [session.start_press_reached(), session.start_press_reached()]
    assert answers == [True, False]
    assert all(isinstance(answer, bool) for answer in answers)
    assert len(entry.browser.page.scripts) == 2
    assert all(START_PRESS_SCRIPT in script for script in entry.browser.page.scripts)


def test_click_calls_the_locators_click_with_no_arguments():
    session, entry = started()
    locator = entry.browser.page.the_locator
    session.click(css("#go"))
    assert locator.clicked_with == [((), {})]
    assert locator.calls == ["click"]


ADDRESS = "http://127.0.0.1:41234/"
OLD_PAGE = [ADDRESS, 1000.5, True, True, True]
OLD_PAGE_TORN_DOWN = [ADDRESS, 1000.5, True, True, False]
ERROR_DOCUMENT = ["chrome-error://chromewebdata/", 1500.5, True, True, False]
BLANK_DOCUMENT = ["about:blank", 1500.5, True, True, False]
ANSWER_PAGE = [f"{ADDRESS}projects/1?created", 2000.5, True, True, False]
THIRD_DOCUMENT = [f"{ADDRESS}tasks/1?added", 3000.5, True, True, False]


def a_session(*answers):
    """A session over checked mocks of Playwright's classes; the page answers in the order given."""
    page = create_autospec(Page, spec_set=True, instance=True)
    page.evaluate.side_effect = list(answers)
    session = WebKitSession(
        library=create_autospec(Playwright, spec_set=True, instance=True),
        browser=create_autospec(Browser, spec_set=True, instance=True),
        page=page,
        release=LIBRARY_RELEASE,
    )
    return session, page


def evaluated(page, position=-1):
    """The function the page evaluated at the position, and the argument it was handed."""
    function, argument = page.evaluate.call_args_list[position].args
    return function, argument


def test_mark_document_evaluates_the_mark_script_with_the_mark():
    session, page = a_session(OLD_PAGE)
    session.mark_document(3)
    function, argument = evaluated(page)
    assert MARK_SCRIPT in function
    assert argument == 3
    assert page.evaluate.call_count == 1


def test_document_replaced_evaluates_the_reading_script_with_the_mark():
    session, page = a_session(OLD_PAGE, ANSWER_PAGE)
    session.mark_document(3)
    session.document_replaced(3)
    function, argument = evaluated(page)
    assert READING_SCRIPT in function
    assert argument == 3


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
    session, _ = a_session(OLD_PAGE, PlaywrightError("gone"), ANSWER_PAGE)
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
    session, _ = a_session(PlaywrightError("gone"))
    with pytest.raises(PlaywrightError):
        session.mark_document(3)

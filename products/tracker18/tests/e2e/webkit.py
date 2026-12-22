"""The WebKit adapter: the one harness module that imports `playwright`.

Serves SRS NFR-11 and acceptance criterion AC-2. NFDR QC-74 keeps the harness behind its own
seams, so replacing Playwright touches this module and nothing above it, and QC-19 keeps the
library out of every module but the end-to-end harness. QC-76 has a leg fail where it would
otherwise fetch what it lacks, so this module never installs a build: a missing one is
`WebKitNotInstalled`. QC-82 has that failure error instead of skip. ADR-0009 records why WebKit
runs as a headless process on every machine, driven through Playwright, and no leg uses Safari.

`WebKit` starts the build the library bundles for this release, headless, and gives back a
`WebKitSession`, which is a `BrowserSession` and exposes no Playwright type. The adapter reads no
setting, file or package metadata itself: the composition root hands it the library's entry point,
the existence check, the library's release and whether `PLAYWRIGHT_BROWSERS_PATH` holds a value.
This module names `sync_playwright` and the library's distribution name for the root to hand back
in, so the root imports no Playwright of its own.

A step builds its locator afresh on every call, so no element outlives a step. The in-page reads
run the scripts the port's module holds, wrapped as a regular function so each script's
`arguments` reaches the element and the handed value. The page's waits are bound by
`WAIT_BOUND_SECONDS`, and the library's timeout is a `WaitedPastBound`. The page's loads are
recorded from the library's events, because the build's timing entries carry no response status.
"""

from __future__ import annotations

from collections.abc import Callable
from pathlib import Path
from typing import Any

from playwright.sync_api import Error as PlaywrightError
from playwright.sync_api import TimeoutError as PlaywrightTimeout
from playwright.sync_api import sync_playwright

from tests.e2e.failures import (
    BrowserDidNotStart,
    NotOnPage,
    WaitedPastBound,
    WebKitNotInstalled,
)
from tests.e2e.pages import (
    BARE_PAGE_SCRIPT,
    COMPUTED_STYLE_SCRIPT,
    DESCRIPTION_SCRIPT,
    FILL_SCRIPT,
    FOCUSED_PROPERTY_SCRIPT,
    IS_FOCUSED_SCRIPT,
    MARK_SCRIPT,
    NAMED_RESOURCES_SCRIPT,
    PROBE,
    PROPERTY_SCRIPT,
    READING_SCRIPT,
    START_PRESS_SCRIPT,
    VISIBLE_SCRIPT,
    BrowserSession,
    DocumentReading,
    PageLoads,
    PageReport,
    ReportedLoads,
)
from tests.e2e.releases import release_with_library
from tests.e2e.targets import CSS, ROLE, Target
from tests.e2e.waiting import WAIT_BOUND_SECONDS

__all__ = [
    "PLAYWRIGHT_DISTRIBUTION",
    "WEBKIT",
    "WebKit",
    "WebKitSession",
    "sync_playwright",
]

WEBKIT = "WebKit"
PLAYWRIGHT_DISTRIBUTION = "playwright"
BUILD_FOLDER_PREFIX = "webkit-"
LIBRARY_ERRORS = (PlaywrightError, OSError)
PROBE_FUNCTION = f"() => {{ {PROBE} }}"
MILLISECONDS = 1000
_READ_TEXT = "(elements) => elements.map((element) => element.textContent)"
_READ_RENDERED = "(elements) => elements.map((element) => element.innerText)"
_ELEMENT_FUNCTION = "(element, value) => (function () {{ {script} }}).apply(null, [element, value])"
_ELEMENTS_FUNCTION = (
    "(elements, value) => elements.map((element) => "
    "(function () {{ {script} }}).apply(null, [element, value]))"
)
_PAGE_FUNCTION = "(value) => (function () {{ {script} }}).apply(null, [value])"
_READY_WORDS = "exactly one {target} to be ready for this step"


def browser_folder(executable: Path) -> Path:
    """The folder that holds the build folders: the parent of the `webkit-<n>` ancestor.

    The ancestor is found by walking the path's parents for the prefix, never by a fixed count of
    levels, because the revision the library asks for differs by machine. A path with no such
    ancestor names the executable's own folder.
    """
    for ancestor in executable.parents:
        if ancestor.name.startswith(BUILD_FOLDER_PREFIX):
            return ancestor.parent
    return executable.parent


def _quietly(action: Callable[[], object]) -> None:
    """Run a close or stop that may find its target already gone, which is not an error."""
    try:
        action()
    except LIBRARY_ERRORS:
        pass


class WebKitSession(BrowserSession):
    """One headless WebKit page, seen without any Playwright type."""

    def __init__(self, *, library: Any, browser: Any, page: Any, release: str) -> None:
        self._library = library
        self._browser = browser
        self._page = page
        self._release = release
        self._closed = False
        self._marked: tuple[int, DocumentReading | None] | None = None
        self._reported = ReportedLoads()
        page.set_default_timeout(WAIT_BOUND_SECONDS * MILLISECONDS)
        page.set_default_navigation_timeout(WAIT_BOUND_SECONDS * MILLISECONDS)
        page.on("request", self._request_started)
        page.on("response", self._response_arrived)
        page.on("requestfailed", self._request_failed)

    def open(self, address: str) -> None:
        """Open the address in the page. A navigation failure propagates."""
        self._within_bound(
            lambda: self._page.goto(address), f"the page at {address} to load completely"
        )

    def report(self) -> PageReport:
        """What the browser says about the document it holds now, read by the probe in the page.

        The response the navigation returned is never read: the probe's own three values decide.
        """
        return PageReport.from_probe(self._page.evaluate(PROBE_FUNCTION))

    def release(self) -> str:
        """The build's version with the library's release in brackets."""
        return self._release

    def reload(self) -> None:
        self._within_bound(self._page.reload, "this page to load completely again")

    def address(self) -> str:
        return str(self._page.url)

    def title(self) -> str:
        return str(self._page.title())

    def content(self) -> str:
        return str(self._page.content())

    def count(self, target: Target) -> int:
        return int(self._locator(target).count())

    def texts(self, target: Target) -> list[str]:
        return [str(text) for text in self._locator(target).evaluate_all(_READ_TEXT)]

    def rendered_texts(self, target: Target) -> list[str]:
        return [str(text) for text in self._locator(target).evaluate_all(_READ_RENDERED)]

    def dom_properties(self, target: Target, name: str) -> list[object]:
        function = _ELEMENTS_FUNCTION.format(script=PROPERTY_SCRIPT)
        return list(self._locator(target).evaluate_all(function, name))

    def value(self, target: Target) -> str:
        return str(self._acting(target, lambda locator: locator.input_value()))

    def dom_attribute(self, target: Target, name: str) -> str | None:
        found = self._acting(target, lambda locator: locator.get_attribute(name))
        return None if found is None else str(found)

    def computed_style(self, target: Target, name: str) -> str:
        return str(self._evaluated(target, COMPUTED_STYLE_SCRIPT, name))

    def visible(self, target: Target) -> bool:
        return bool(self._evaluated(target, VISIBLE_SCRIPT))

    def focused(self, target: Target) -> bool:
        return bool(self._evaluated(target, IS_FOCUSED_SCRIPT))

    def description(self, target: Target) -> str:
        return str(self._evaluated(target, DESCRIPTION_SCRIPT))

    def focused_property(self, name: str) -> object:
        return self._page.evaluate(_PAGE_FUNCTION.format(script=FOCUSED_PROPERTY_SCRIPT), name)

    def loads(self) -> PageLoads:
        function = _PAGE_FUNCTION.format(script=NAMED_RESOURCES_SCRIPT)
        return self._reported.loads([str(address) for address in self._page.evaluate(function)])

    def fill(self, target: Target, value: str) -> None:
        """Set the value through the element's own setter, as the other legs do, for every fill.

        WebKit keeps an emptied date field invalid for its form, after the library's own fill and
        after the setter alike, until the field's custom validity is set again, which the shared
        script does. It dispatches only `input` and `change`, and clicks nothing.
        """
        self._evaluated(target, FILL_SCRIPT, value)

    def type_keys(self, target: Target, text: str) -> None:
        self._acting(target, lambda locator: locator.press_sequentially(text))

    def press(self, target: Target, key: str) -> None:
        self._acting(target, lambda locator: locator.press(key))

    def click(self, target: Target) -> None:
        self._acting(target, lambda locator: locator.click())

    def mark_document(self, mark: int) -> None:
        answer = self._page.evaluate(_PAGE_FUNCTION.format(script=MARK_SCRIPT), mark)
        self._marked = (mark, DocumentReading.from_probe(answer))

    def document_replaced(self, mark: int) -> bool:
        if self._marked is None or self._marked[0] != mark or self._marked[1] is None:
            return False
        try:
            answer = self._page.evaluate(_PAGE_FUNCTION.format(script=READING_SCRIPT), mark)
        except PlaywrightError:
            return False
        reading = DocumentReading.from_probe(answer)
        return reading is not None and reading.replaces(self._marked[1])

    def hold_bare_page(self) -> None:
        self._page.evaluate(_PAGE_FUNCTION.format(script=BARE_PAGE_SCRIPT))

    def start_press_reached(self) -> bool:
        return bool(self._page.evaluate(_PAGE_FUNCTION.format(script=START_PRESS_SCRIPT)))

    def close(self) -> None:
        """Close the browser, then stop the library, each best-effort and each only once."""
        if self._closed:
            return
        self._closed = True
        try:
            _quietly(self._browser.close)
        finally:
            _quietly(self._library.stop)

    def _request_started(self, request: Any) -> None:
        if request.is_navigation_request() and request.frame == self._page.main_frame:
            self._reported.navigation_started()

    def _response_arrived(self, response: Any) -> None:
        request = response.request
        is_document = request.is_navigation_request() and request.frame == self._page.main_frame
        self._reported.answered(response.url, response.status, is_document=is_document)

    def _request_failed(self, request: Any) -> None:
        self._reported.failed(request.url)

    def _within_bound(self, action: Callable[[], object], expected: str) -> None:
        try:
            action()
        except PlaywrightTimeout as error:
            raise WaitedPastBound(expected, WAIT_BOUND_SECONDS) from error

    def _locator(self, target: Target) -> Any:
        """A locator for the target, built afresh from the page or from its scope's locator."""
        context = self._page if target.scope is None else self._locator(target.scope)
        if target.kind is CSS:
            return context.locator(target.text)
        if target.kind is ROLE:
            return context.get_by_role(target.role, name=target.text, exact=False).filter(
                visible=True
            )
        return context.get_by_label(target.text, exact=False).filter(visible=True)

    def _acting(self, target: Target, act: Callable[[Any], Any]) -> Any:
        """Act on the one match: `NotOnPage` unless exactly one, `WaitedPastBound` past the bound."""
        locator = self._locator(target)
        found = int(locator.count())
        if found != 1:
            raise NotOnPage(target.describe(), found)
        try:
            return act(locator)
        except PlaywrightTimeout as error:
            expected = _READY_WORDS.format(target=target.describe())
            raise WaitedPastBound(expected, WAIT_BOUND_SECONDS) from error

    def _evaluated(self, target: Target, script: str, *values: object) -> Any:
        function = _ELEMENT_FUNCTION.format(script=script)
        return self._acting(target, lambda locator: locator.evaluate(function, *values))


class WebKit:
    """The start of one headless WebKit session, with every collaborator handed in."""

    def __init__(
        self,
        *,
        start_playwright: Callable[[], Any],
        build_present: Callable[[Path], bool],
        library_release: str,
        browsers_path_set: bool,
    ) -> None:
        self._start_playwright = start_playwright
        self._build_present = build_present
        self._library_release = library_release
        self._browsers_path_set = browsers_path_set

    def start(self) -> WebKitSession:
        """Launch the bundled build headless, and give its session.

        Raises `WebKitNotInstalled` when the executable the library names is not present, decided
        before any launch and never by matching the library's text. Raises `BrowserDidNotStart`,
        carrying the library's error, when the library or the build does not start. No library
        process is left running after either raise, or after any other error.
        """
        try:
            library = self._start_playwright().start()
        except LIBRARY_ERRORS as error:
            raise BrowserDidNotStart(WEBKIT, error) from error
        browser = None
        started = False
        try:
            executable = Path(library.webkit.executable_path)
            if not self._build_present(executable):
                raise WebKitNotInstalled(browser_folder(executable), self._browsers_path_set)
            browser = library.webkit.launch(headless=True)
            page = browser.new_page()
            release = release_with_library(
                str(browser.version), PLAYWRIGHT_DISTRIBUTION, self._library_release
            )
            started = True
            return WebKitSession(library=library, browser=browser, page=page, release=release)
        except LIBRARY_ERRORS as error:
            raise BrowserDidNotStart(WEBKIT, error) from error
        finally:
            if not started:
                if browser is not None:
                    _quietly(browser.close)
                _quietly(library.stop)

"""The Selenium adapter: the one harness module that imports `selenium`.

Serves SRS NFR-11 and acceptance criterion AC-2. NFDR QC-74 keeps the harness behind its own
seams, so replacing Selenium touches this module and nothing above it, and QC-19 keeps Selenium
out of every module but the end-to-end harness. QC-76 has no driver ever fetched. ADR-0008
records why Chrome and Firefox run in containers and why a page is never fetched, parsed or drawn
any other way than the browser's own. WebKit is not driven here: its adapter is
`tests/e2e/webkit.py`.

`Drivers` is the port and its adapter in one plain class. It is built at the composition root with
Selenium's `Remote` constructor and with the call that opens an address, so this module builds no
Selenium object at import time and reads no setting. This module names that constructor for the
composition root to hand back in, so the root imports no Selenium of its own. `Session` wraps one
WebDriver session as a `BrowserSession` and exposes no Selenium type to the legs above it.

A step resolves its target on every call and keeps no element across steps. An element that went
stale is looked for again once, then counts as not found. Text is read from `textContent` and
`innerText`, an attribute with `get_dom_attribute` as the markup wrote it, and the in-page reads
through the scripts the port's module holds, so no read is written twice. Typing and keys use Element
Send Keys, which focuses the element and sends each character as a key press. A page load and a
script are bound by `WAIT_BOUND_SECONDS`, and a load past it is `WaitedPastBound`.
"""

from __future__ import annotations

import json
import time
from collections.abc import Callable
from typing import Any, TypeVar
from urllib.parse import urlunsplit

from selenium.common.exceptions import (
    NoSuchElementException,
    StaleElementReferenceException,
    TimeoutException,
    WebDriverException,
)
from selenium.webdriver import ChromeOptions, FirefoxOptions, Remote
from selenium.webdriver.common.by import By
from selenium.webdriver.common.keys import Keys

from tests.e2e.failures import (
    BrowserDidNotStart,
    NotOnPage,
    WaitedPastBound,
    driver_not_ready_reason,
)
from tests.e2e.matching import name_matches
from tests.e2e.pages import (
    BARE_PAGE_SCRIPT,
    COMPUTED_STYLE_SCRIPT,
    DESCRIPTION_SCRIPT,
    FILL_SCRIPT,
    FOCUSED_PROPERTY_SCRIPT,
    IS_FOCUSED_SCRIPT,
    LOADS_PROBE,
    MARK_SCRIPT,
    PROBE,
    PROPERTY_SCRIPT,
    READING_SCRIPT,
    START_PRESS_SCRIPT,
    VISIBLE_SCRIPT,
    BrowserSession,
    DocumentReading,
    PageLoads,
    PageReport,
)
from tests.e2e.targets import CSS, ROLE, Target
from tests.e2e.waiting import WAIT_BOUND_SECONDS
from tests.e2e.way_across import HOST_IN_CONTAINER

__all__ = [
    "CHROME",
    "FIREFOX",
    "Drivers",
    "Remote",
    "Session",
]

CHROME = "Chrome"
FIREFOX = "Firefox"
DRIVER_READY_WITHIN_SECONDS = 60
DRIVER_POLL_SECONDS = 0.5
DRIVER_STATUS_PATH = "/status"
DRIVER_STATUS_TIMEOUT_SECONDS = 5.0
SCHEME = "http"
NO_LOOPBACK_BYPASS = "<-loopback>"
FIREFOX_PROXY_TYPE_MANUAL = 1
ENTER = "Enter"
_Read = TypeVar("_Read")


class Session(BrowserSession):
    """One WebDriver session, seen without any Selenium type."""

    def __init__(self, driver: Any) -> None:
        self._driver = driver
        self._marked: tuple[int, DocumentReading | None] | None = None
        driver.set_page_load_timeout(WAIT_BOUND_SECONDS)
        driver.set_script_timeout(WAIT_BOUND_SECONDS)

    def open(self, address: str) -> None:
        """Open the address in the session's browser."""
        self._load(lambda: self._driver.get(address), f"the page at {address} to load completely")

    def report(self) -> PageReport:
        """What the browser says about the document it holds now."""
        return PageReport.from_probe(self._driver.execute_script(PROBE))

    def release(self) -> str:
        """The browser release the session reported, unchanged."""
        return str(self._driver.capabilities["browserVersion"])

    def close(self) -> None:
        """End the session. Best-effort: a browser that is already gone is not an error here."""
        try:
            self._driver.quit()
        except (WebDriverException, OSError):
            pass

    def reload(self) -> None:
        self._load(self._driver.refresh, "this page to load completely again")

    def address(self) -> str:
        return str(self._driver.current_url)

    def title(self) -> str:
        return str(self._driver.title)

    def content(self) -> str:
        return str(self._driver.page_source)

    def count(self, target: Target) -> int:
        return len(self._each(target, lambda element: element))

    def texts(self, target: Target) -> list[str]:
        return self._each(target, lambda element: str(element.get_property("textContent")))

    def rendered_texts(self, target: Target) -> list[str]:
        return self._each(target, lambda element: str(element.get_property("innerText")))

    def dom_properties(self, target: Target, name: str) -> list[object]:
        return self._each(
            target, lambda element: self._driver.execute_script(PROPERTY_SCRIPT, element, name)
        )

    def value(self, target: Target) -> str:
        return str(self._on_one(target, lambda element: element.get_property("value")))

    def dom_attribute(self, target: Target, name: str) -> str | None:
        return self._on_one(target, lambda element: element.get_dom_attribute(name))

    def computed_style(self, target: Target, name: str) -> str:
        return str(self._run_on_one(target, COMPUTED_STYLE_SCRIPT, name))

    def visible(self, target: Target) -> bool:
        return bool(self._run_on_one(target, VISIBLE_SCRIPT))

    def focused(self, target: Target) -> bool:
        return bool(self._run_on_one(target, IS_FOCUSED_SCRIPT))

    def description(self, target: Target) -> str:
        return str(self._run_on_one(target, DESCRIPTION_SCRIPT))

    def focused_property(self, name: str) -> object:
        return self._driver.execute_script(FOCUSED_PROPERTY_SCRIPT, name)

    def loads(self) -> PageLoads:
        return PageLoads.from_probe(self._driver.execute_script(LOADS_PROBE))

    def fill(self, target: Target, value: str) -> None:
        self._run_on_one(target, FILL_SCRIPT, value)

    def type_keys(self, target: Target, text: str) -> None:
        self._on_one(target, lambda element: element.send_keys(text))

    def press(self, target: Target, key: str) -> None:
        if key != ENTER and len(key) != 1:
            raise ValueError(f"A step presses Enter or one character, not {key!r}.")
        sent = Keys.ENTER if key == ENTER else key
        self._on_one(target, lambda element: element.send_keys(sent))

    def click(self, target: Target) -> None:
        self._on_one(target, lambda element: element.click())

    def mark_document(self, mark: int) -> None:
        answer = self._driver.execute_script(MARK_SCRIPT, mark)
        self._marked = (mark, DocumentReading.from_probe(answer))

    def document_replaced(self, mark: int) -> bool:
        if self._marked is None or self._marked[0] != mark or self._marked[1] is None:
            return False
        try:
            answer = self._driver.execute_script(READING_SCRIPT, mark)
        except WebDriverException:
            return False
        reading = DocumentReading.from_probe(answer)
        return reading is not None and reading.replaces(self._marked[1])

    def hold_bare_page(self) -> None:
        self._driver.execute_script(BARE_PAGE_SCRIPT)

    def start_press_reached(self) -> bool:
        return bool(self._driver.execute_script(START_PRESS_SCRIPT))

    def _load(self, load: Callable[[], object], expected: str) -> None:
        try:
            load()
        except TimeoutException as error:
            raise WaitedPastBound(expected, WAIT_BOUND_SECONDS) from error

    def _elements(self, target: Target) -> list[Any]:
        """The elements the target finds now, in document order, resolved afresh."""
        if target.scope is None:
            return self._found(self._driver, target)
        return [
            element
            for scope in self._elements(target.scope)
            for element in self._found(scope, target)
        ]

    def _found(self, context: Any, target: Target) -> list[Any]:
        if target.kind is CSS:
            return list(context.find_elements(By.CSS_SELECTOR, target.text))
        candidates = context.find_elements(By.CSS_SELECTOR, ", ".join(target.candidates))
        return [element for element in candidates if self._is_the_target(element, target)]

    def _is_the_target(self, element: Any, target: Target) -> bool:
        if not element.is_displayed():
            return False
        if target.kind is ROLE and element.aria_role != target.role:
            return False
        return name_matches(str(element.accessible_name), target.text)

    def _each(self, target: Target, read: Callable[[Any], _Read]) -> list[_Read]:
        """Read each match; a stale element is looked for again once, then counts as none."""
        for _ in range(2):
            try:
                return [read(element) for element in self._elements(target)]
            except StaleElementReferenceException:
                continue
        return []

    def _on_one(self, target: Target, act: Callable[[Any], _Read]) -> _Read:
        """Act on the one match; `NotOnPage` unless exactly one matches, even after a retry."""
        found = 0
        for _ in range(2):
            try:
                elements = self._elements(target)
                found = len(elements)
                if found != 1:
                    break
                return act(elements[0])
            except StaleElementReferenceException:
                found = 0
            except NoSuchElementException:
                found = 0
                break
        raise NotOnPage(target.describe(), found)

    def _run_on_one(self, target: Target, script: str, *values: object) -> Any:
        return self._on_one(
            target, lambda element: self._driver.execute_script(script, element, *values)
        )


def _chrome_options(proxy_port: int) -> ChromeOptions:
    options = ChromeOptions()
    options.add_argument("--headless")
    options.add_argument(f"--proxy-server={HOST_IN_CONTAINER}:{proxy_port}")
    options.add_argument(f"--proxy-bypass-list={NO_LOOPBACK_BYPASS}")
    options.add_argument("--no-sandbox")
    return options


def _firefox_options(proxy_port: int) -> FirefoxOptions:
    options = FirefoxOptions()
    options.add_argument("-headless")
    options.set_preference("network.proxy.type", FIREFOX_PROXY_TYPE_MANUAL)
    options.set_preference("network.proxy.http", HOST_IN_CONTAINER)
    options.set_preference("network.proxy.http_port", proxy_port)
    options.set_preference("network.proxy.allow_hijacking_localhost", True)
    return options


def _driver_url(driver_address: tuple[str, int], path: str = "") -> str:
    host, port = driver_address
    return urlunsplit((SCHEME, f"{host}:{port}", path, "", ""))


class Drivers:
    """The browsers the legs drive through Selenium: Chrome and Firefox, in their containers."""

    def __init__(
        self,
        *,
        remote: Callable[..., Any],
        open_url: Callable[..., Any],
    ) -> None:
        self._remote = remote
        self._open_url = open_url

    def remote(self, *, browser: str, driver_address: tuple[str, int], proxy_port: int) -> Session:
        """A headless Chrome or Firefox session through the driver at the address, proxied.

        Raises `BrowserDidNotStart`, carrying the error, when the driver is not ready in time or
        the session cannot be opened.
        """
        options = _chrome_options(proxy_port) if browser == CHROME else _firefox_options(proxy_port)
        self._wait_until_ready(browser, driver_address)
        try:
            driver = self._remote(command_executor=_driver_url(driver_address), options=options)
        except (WebDriverException, OSError) as error:
            raise BrowserDidNotStart(browser, error) from error
        return Session(driver)

    def _wait_until_ready(self, browser: str, driver_address: tuple[str, int]) -> None:
        status_address = _driver_url(driver_address, DRIVER_STATUS_PATH)
        end = time.monotonic() + DRIVER_READY_WITHIN_SECONDS
        while True:
            if self._reports_ready(status_address):
                return
            if time.monotonic() >= end:
                raise BrowserDidNotStart(
                    browser, driver_not_ready_reason(DRIVER_READY_WITHIN_SECONDS)
                )
            time.sleep(DRIVER_POLL_SECONDS)

    def _reports_ready(self, status_address: str) -> bool:
        try:
            with self._open_url(status_address, timeout=DRIVER_STATUS_TIMEOUT_SECONDS) as answer:
                return bool(json.load(answer).get("value", {}).get("ready"))
        except (OSError, ValueError):
            return False

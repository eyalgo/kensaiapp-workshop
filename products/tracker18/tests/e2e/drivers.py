"""The Selenium adapter: the one harness module that imports `selenium`.

Serves SRS NFR-11 and acceptance criterion AC-2. NFDR QC-74 keeps the harness behind its own
seams, so replacing Selenium touches this module and nothing above it, and QC-19 keeps Selenium
out of every module but the end-to-end harness. QC-76 has Safari start from the driver the
machine ships, so no driver is ever fetched. ADR-0008 records why the browsers run in containers
and why a page is never fetched, parsed or drawn any other way than the browser's own.

`Drivers` is the port and its adapter in one plain class. It is built at the composition root with
Selenium's `Remote`, `Safari` and Safari `Service` constructors, and with the call that opens an
address, so this module builds no Selenium object at import time and reads no setting. This module
names those three constructors for the composition root to hand back in, so the root imports no
Selenium of its own. `Session` wraps one WebDriver session and exposes no Selenium type to the legs
above it.
"""

from __future__ import annotations

import json
import time
from collections.abc import Callable
from typing import Any
from urllib.parse import urlunsplit

from selenium.common.exceptions import WebDriverException
from selenium.webdriver import ChromeOptions, FirefoxOptions, Remote, Safari
from selenium.webdriver.safari.service import Service

from tests.e2e.failures import (
    BrowserDidNotStart,
    SafariDidNotStart,
    driver_not_ready_reason,
)
from tests.e2e.pages import PROBE, PageReport
from tests.e2e.way_across import HOST_IN_CONTAINER

__all__ = [
    "CHROME",
    "FIREFOX",
    "SAFARI_DRIVER",
    "Drivers",
    "Remote",
    "Safari",
    "Service",
    "Session",
]

SAFARI_DRIVER = "/usr/bin/safaridriver"
CHROME = "Chrome"
FIREFOX = "Firefox"
DRIVER_READY_WITHIN_SECONDS = 60
DRIVER_POLL_SECONDS = 0.5
DRIVER_STATUS_PATH = "/status"
DRIVER_STATUS_TIMEOUT_SECONDS = 5.0
SCHEME = "http"
NO_LOOPBACK_BYPASS = "<-loopback>"
FIREFOX_PROXY_TYPE_MANUAL = 1


class Session:
    """One WebDriver session, seen without any Selenium type."""

    def __init__(self, driver: Any) -> None:
        self._driver = driver

    def open(self, address: str) -> None:
        """Open the address in the session's browser."""
        self._driver.get(address)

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
    """The browsers the legs drive: Selenium's remote sessions and Safari's own driver."""

    def __init__(
        self,
        *,
        remote: Callable[..., Any],
        safari: Callable[..., Any],
        service: Callable[..., Any],
        open_url: Callable[..., Any],
    ) -> None:
        self._remote = remote
        self._safari = safari
        self._service = service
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

    def safari(self) -> Session:
        """A Safari session through the driver the machine ships; `SafariDidNotStart` otherwise."""
        try:
            driver = self._safari(service=self._service(executable_path=SAFARI_DRIVER))
        except (WebDriverException, OSError) as error:
            raise SafariDidNotStart(error) from error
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

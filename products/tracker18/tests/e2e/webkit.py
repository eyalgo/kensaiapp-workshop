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
"""

from __future__ import annotations

from collections.abc import Callable
from pathlib import Path
from typing import Any

from playwright.sync_api import Error as PlaywrightError
from playwright.sync_api import sync_playwright

from tests.e2e.failures import BrowserDidNotStart, WebKitNotInstalled
from tests.e2e.pages import PROBE, BrowserSession, PageReport
from tests.e2e.releases import release_with_library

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

    def open(self, address: str) -> None:
        """Open the address in the page. A navigation failure propagates."""
        self._page.goto(address)

    def report(self) -> PageReport:
        """What the browser says about the document it holds now, read by the probe in the page.

        The response the navigation returned is never read: the probe's own three values decide.
        """
        return PageReport.from_probe(self._page.evaluate(PROBE_FUNCTION))

    def release(self) -> str:
        """The build's version with the library's release in brackets."""
        return self._release

    def close(self) -> None:
        """Close the browser, then stop the library, each best-effort and each only once."""
        if self._closed:
            return
        self._closed = True
        try:
            _quietly(self._browser.close)
        finally:
            _quietly(self._library.stop)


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

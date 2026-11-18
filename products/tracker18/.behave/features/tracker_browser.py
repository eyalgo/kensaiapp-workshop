"""The browser a scenario reads the tracker's pages in: headless Chromium, through Playwright for
Python, opened as the starter's browser way in (`.behave/features/browser_way_in.py`) opens it, and kept
open across the scenario's steps, so a step can follow a link, fill a field and press a button.

The starter's file is left as it is. This one reuses its messages for a machine with no Chromium,
or without the system libraries Chromium loads.
"""

from __future__ import annotations

from collections.abc import Iterator
from contextlib import contextmanager

from browser_way_in import (
    CHROMIUM_MISSING,
    LIBRARIES_MISSING,
    MISSING_BROWSER_SIGN,
    MISSING_LIBRARIES_SIGNS,
    ChromiumMissing,
    LibrariesMissing,
)
from playwright.sync_api import Error, Page, sync_playwright


def _names_missing_libraries(error: Exception) -> bool:
    return any(sign in str(error) for sign in MISSING_LIBRARIES_SIGNS)


@contextmanager
def browser_page() -> Iterator[Page]:
    """One page in headless Chromium, open until the context ends."""
    try:
        playwright = sync_playwright().start()
    except Exception as error:
        if _names_missing_libraries(error):
            raise LibrariesMissing(LIBRARIES_MISSING) from error
        raise
    try:
        try:
            browser = playwright.chromium.launch(headless=True)
        except Error as error:
            if MISSING_BROWSER_SIGN in str(error):
                raise ChromiumMissing(CHROMIUM_MISSING) from error
            if _names_missing_libraries(error):
                raise LibrariesMissing(LIBRARIES_MISSING) from error
            raise
        try:
            yield browser.new_page()
        finally:
            browser.close()
    finally:
        playwright.stop()

"""Fetch the Chrome, Edge and Firefox drivers once, so the end-to-end run needs no network.

Run by hand, `uv run python tests/e2e/fetch_drivers.py`, from the product root or from the
repository root. No test imports it or runs it (NFDR QC-76), because it is the one step that needs
the network and the end-to-end run is offline (ADR-0005). It fetches drivers only: no browser is
downloaded, no session is started, and no other browser is named. The drivers land in Selenium's
own cache, `~/.cache/selenium`, which the driver manager chooses (SDD RT-4).

For each browser, in the order Chrome, Edge, Firefox, it prints one line:

- `<Browser>: driver fetched`, `<Browser>: driver already cached` or `<Browser>: not installed`,
  on stdout;
- `<Browser>: driver could not be fetched`, with a short reason after ` — ` when there is one, on
  stderr.

The exit status is 0 when no line is a `could not be fetched` line, and 1 otherwise. A failure for
one browser does not stop the next.

It imports the standard library and `selenium` only, because the script's own folder is the one
first on the import path when it is run as a path, and so nothing of the tracker is reachable.
"""

from __future__ import annotations

import ast
import logging
import sys
from enum import Enum
from typing import TextIO

from selenium.common import WebDriverException
from selenium.webdriver.common.selenium_manager import SeleniumManager

# Each pair is the word a line prints and the driver manager's own name for the browser.
BROWSERS = (("Chrome", "chrome"), ("Edge", "edge"), ("Firefox", "firefox"))
# `--avoid-browser-download` keeps the manager from fetching a browser. `--skip-driver-in-path`
# makes the answer about the manager's cache and not about a driver found on `PATH`.
MANAGER_OPTIONS = ["--avoid-browser-download", "--skip-driver-in-path"]
# Left in the lookup alone: it keeps the manager from fetching anything. It is the manager's own
# per-call option, and neither a variable of this process nor a cache location.
OFFLINE_OPTION = "--offline"
MANAGER_LOGGER = "selenium.webdriver.common.selenium_manager"
SEPARATOR = " — "


class DriverFetchError(Exception):
    """The driver manager could not report a driver for a browser. The message is one line."""


class Lookup(Enum):
    NOT_INSTALLED = "not installed"
    CACHED = "driver already cached"
    NOT_CACHED = "not cached"


class DriverManager:
    """What the run asks of the driver manager. This class is the port, by its two methods, and
    the real implementation, by their bodies, which `main` builds once and hands in."""

    def lookup(self, browser: str) -> Lookup:
        """Whether `browser` is installed, and its matching driver cached, asked of the manager
        offline. Raises `DriverFetchError` when the manager cannot answer."""
        report = self._ask([OFFLINE_OPTION, *MANAGER_OPTIONS], browser)
        if not report.get("browser_path"):
            return Lookup.NOT_INSTALLED
        return Lookup.CACHED if report.get("driver_path") else Lookup.NOT_CACHED

    def fetch(self, browser: str) -> None:
        """Fetch the matching driver for `browser`, online. Returns when the manager reports a
        driver, and raises `DriverFetchError` otherwise."""
        report = self._ask(MANAGER_OPTIONS, browser)
        if not report.get("driver_path"):
            raise DriverFetchError("the driver manager reported no driver")

    @staticmethod
    def _ask(options: list[str], browser: str) -> dict:
        try:
            return SeleniumManager().binary_paths(["--browser", browser, *options])
        except WebDriverException as error:
            raise DriverFetchError(one_line_reason(error)) from error


def one_line_reason(error: WebDriverException) -> str:
    """The manager's own message, as one line.

    The wrapper's text is its command on the first line and then the manager's report as a
    dictionary, and the manager's standard error after it when it wrote any. The report's
    `message` is the reason when it is there, and the last line otherwise.
    """
    lines = [line.strip() for line in str(error.msg).splitlines() if line.strip()]
    if len(lines) < 2:
        return ""
    try:
        report = ast.literal_eval(lines[1])
    except (ValueError, SyntaxError):
        return lines[-1]
    message = report.get("message") if isinstance(report, dict) else None
    return " ".join(str(message).split()) if message else lines[-1]


def run(*, manager: DriverManager, stdout: TextIO, stderr: TextIO) -> int:
    """Print one line for each browser, and return 1 when any line was a failure, else 0."""
    status = 0
    for label, browser in BROWSERS:
        try:
            state = manager.lookup(browser)
            if state is Lookup.NOT_CACHED:
                manager.fetch(browser)
                print(f"{label}: driver fetched", file=stdout)
            else:
                print(f"{label}: {state.value}", file=stdout)
        except DriverFetchError as error:
            reason = f"{SEPARATOR}{error}" if str(error) else ""
            print(f"{label}: driver could not be fetched{reason}", file=stderr)
            status = 1
    return status


def main(argv: list[str] | None = None) -> int:
    """The one place the real manager is built. `argv` is accepted so a caller can drive it."""
    # A handler on the manager's logger keeps its warnings off stderr, where Python's last-resort
    # handler would print them and break the rule that stderr is empty on a run with no failure.
    logging.getLogger(MANAGER_LOGGER).addHandler(logging.NullHandler())
    return run(manager=DriverManager(), stdout=sys.stdout, stderr=sys.stderr)


if __name__ == "__main__":
    sys.exit(main())

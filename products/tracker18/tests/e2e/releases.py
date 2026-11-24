"""The release lines: which release of each browser a run drove, printed at the end of its output.

Serves SRS NFR-11 and acceptance criterion AC-2. NFDR QC-74 keeps the harness behind its own
seams. A browser whose session started gets one line, `<Browser> release: <version>, <count>`,
with the version the driver reported for the session, unchanged, and the number of launches it took
to start it, whether its tests then passed or failed. WebKit's version reads
`<version> (<library> <release>)`, the browser build's own version and the library that drove it,
and the count stands after its bracket: `WebKit release: 27.2 (playwright 1.65.2), 2 launches`. A
browser that did not start gets none. The lines follow the order the legs run in.

The module is a pytest plugin: it loads with `-p tests.e2e.releases`, and the end-to-end conftest
binds its fixture and its hook in its own namespace. The one `ReleaseLines` of a run lives on that
run's config, so a second run in the same process starts with none.
"""

from __future__ import annotations

import pytest

LEG_ORDER = ("Chrome", "Firefox", "WebKit")
LINE_SHAPE = "{browser} release: {version}, {launches}"
RELEASE_LINES_KEY: pytest.StashKey[ReleaseLines] = pytest.StashKey()


def release_with_library(version: str, library: str, release: str) -> str:
    """A browser's version with the library that drove it and that library's release in brackets."""
    return f"{version} ({library} {release})"


def launch_count(launches: int) -> str:
    """A number of launches written as a count: `1 launch`, and `<n> launches` for 2 or more."""
    return f"{launches} launch" if launches == 1 else f"{launches} launches"


class ReleaseLines:
    """The release of each browser a run started, kept once per browser."""

    def __init__(self) -> None:
        self._releases: dict[str, tuple[str, int]] = {}

    def record(self, browser: str, version: str, launches: int) -> None:
        """Keep the browser's first release and launch count; a later record changes nothing."""
        self._releases.setdefault(browser, (version, launches))

    def lines(self) -> list[str]:
        """One line per recorded browser: the legs in their order, then any other as recorded."""
        known = [browser for browser in LEG_ORDER if browser in self._releases]
        others = [browser for browser in self._releases if browser not in LEG_ORDER]
        return [
            LINE_SHAPE.format(
                browser=browser,
                version=self._releases[browser][0],
                launches=launch_count(self._releases[browser][1]),
            )
            for browser in known + others
        ]


def _lines_of(config: pytest.Config) -> ReleaseLines:
    return config.stash.setdefault(RELEASE_LINES_KEY, ReleaseLines())


@pytest.fixture
def release_lines(request: pytest.FixtureRequest) -> ReleaseLines:
    """The run's one `ReleaseLines`."""
    return _lines_of(request.config)


def pytest_terminal_summary(terminalreporter: pytest.TerminalReporter) -> None:
    """Write each recorded release on its own line in the run's output."""
    for line in _lines_of(terminalreporter.config).lines():
        terminalreporter.write_line(line)

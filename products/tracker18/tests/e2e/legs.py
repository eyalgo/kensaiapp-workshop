"""The legs: which browsers an end-to-end run drives, and how each one is started.

Serves SRS NFR-11 and acceptance criterion AC-2. NFDR QC-74 keeps the harness behind its own
seams, QC-76 has a leg fail where it would otherwise build or pull an image, QC-82 has no leg
skipped for what the machine lacks, QC-86 has a browser open the tracker at its own loopback
address, and QC-88 has the run reach one container runtime through one socket.

Chrome and Firefox each run in a container the harness starts from an image already built;
WebKit runs as a headless process the Playwright library starts from the build it already holds
on the machine, on every machine alike, and never touches the runtime, an image, a container or
the way across. Every collaborator is handed in, so this module reads no setting and
builds nothing concrete: the composition root builds them. An unexpected error reaches the caller
unchanged, so pytest prints it and nothing turns it into a skip.
"""

from __future__ import annotations

from collections.abc import Callable, Iterator
from contextlib import AbstractContextManager, contextmanager
from dataclasses import dataclass
from pathlib import Path

from tests.e2e.containers import browser_container, find_image, image_name
from tests.e2e.drivers import CHROME as CHROME_BROWSER
from tests.e2e.drivers import FIREFOX as FIREFOX_BROWSER
from tests.e2e.drivers import Drivers
from tests.e2e.pages import BrowserSession, page_opened
from tests.e2e.releases import ReleaseLines
from tests.e2e.runtime import Engine, socket_path
from tests.e2e.webkit import WEBKIT as WEBKIT_BROWSER
from tests.e2e.webkit import WebKit

LOOPBACK = "127.0.0.1"
CHROMEDRIVER_PORT = 9515
GECKODRIVER_PORT = 4444


@dataclass(frozen=True)
class Leg:
    """One browser the run drives: its name, and the id every one of its tests carries."""

    name: str
    test_id: str


@dataclass(frozen=True)
class ContainerLeg(Leg):
    """A browser that runs in a container: its build definition and its driver's command."""

    definition: str
    command: list[str]
    driver_port: int


CHROME = ContainerLeg(
    CHROME_BROWSER,
    "chrome",
    "images/chrome/Dockerfile",
    ["chromedriver", f"--port={CHROMEDRIVER_PORT}", "--allowed-ips=", "--allowed-origins=*"],
    CHROMEDRIVER_PORT,
)
FIREFOX = ContainerLeg(
    FIREFOX_BROWSER,
    "firefox",
    "images/firefox/Dockerfile",
    [
        "geckodriver",
        "--host",
        "0.0.0.0",
        "--port",
        str(GECKODRIVER_PORT),
        "--allow-hosts",
        LOOPBACK,
        "localhost",
    ],
    GECKODRIVER_PORT,
)
WEBKIT = Leg(WEBKIT_BROWSER, "webkit")
LEGS: list[Leg] = [CHROME, FIREFOX, WEBKIT]


class DrivenBrowser:
    """The one thing a test sees: a started browser, the page it opened, and its release."""

    def __init__(self, session: BrowserSession, *, tracker_port: int, release: str) -> None:
        self._session = session
        self._tracker_port = tracker_port
        self._opened: str | None = None
        self.release = release

    def open(self, path: str) -> None:
        """Open the run's tracker at the path, at its own loopback address."""
        self._opened = f"http://127.0.0.1:{self._tracker_port}{path}"
        self._session.open(self._opened)

    def page_opened(self) -> bool:
        """True when the browser's document is the address opened, a success, with content."""
        if self._opened is None:
            return False
        return page_opened(self._session.report(), self._opened)


@contextmanager
def _driving(
    session: BrowserSession, releases: ReleaseLines, leg: Leg, tracker_port: int
) -> Iterator[DrivenBrowser]:
    """Record the leg's release once its session is up, yield it, and close the session."""
    try:
        release = session.release()
        releases.record(leg.name, release)
        yield DrivenBrowser(session, tracker_port=tracker_port, release=release)
    finally:
        session.close()


@contextmanager
def drive_in_container(
    leg: ContainerLeg,
    *,
    docker_host: str | None,
    open_engine: Callable[[Path], Engine],
    definition_text: str,
    way_across: Callable[[int], AbstractContextManager[int]],
    drivers: Drivers,
    releases: ReleaseLines,
    tracker_port: int,
) -> Iterator[DrivenBrowser]:
    """Start the leg's browser in a container from an image already built; yield it driven.

    The socket is read first, so an unreadable setting fails before any request. The session
    closes first, then the container is removed, then the way across closes, however the body ends.
    """
    socket = socket_path(docker_host)
    engine = open_engine(socket)
    engine.ping()
    image_id = find_image(engine, image_name(definition_text, leg.definition), browser=leg.name)
    with (
        way_across(tracker_port) as proxy_port,
        browser_container(
            engine,
            image_id=image_id,
            command=leg.command,
            driver_port=leg.driver_port,
            browser=leg.name,
        ) as container,
    ):
        session = drivers.remote(
            browser=leg.name, driver_address=container.driver_address, proxy_port=proxy_port
        )
        with _driving(session, releases, leg, tracker_port) as browser:
            yield browser


@contextmanager
def drive_webkit(
    *, webkit: WebKit, releases: ReleaseLines, tracker_port: int
) -> Iterator[DrivenBrowser]:
    """Start WebKit through its adapter, once; the runtime and the drivers are never touched."""
    session = webkit.start()
    with _driving(session, releases, WEBKIT, tracker_port) as browser:
        yield browser

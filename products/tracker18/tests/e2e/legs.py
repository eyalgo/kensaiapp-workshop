"""The legs: which browsers an end-to-end run drives, and how each one is started.

Serves SRS NFR-11 and acceptance criterion AC-2. NFDR QC-74 keeps the harness behind its own
seams, QC-76 has a leg fail where it would otherwise build or pull an image, QC-82 has no leg
skipped for what the machine lacks, QC-86 has a browser open the tracker at its own loopback
address, and QC-88 has the run reach one container runtime through one socket.

Every leg starts through the start press (`starting.start_pressed`): the browser holds a bare page
and its first pointer press is aimed at the page's one button, and a browser whose press misses is
launched again, up to the one fixed limit, and fails once, naming the fault, when every launch
misses. A container leg launches again in the container it already has, so a relaunch reaches
neither the runtime nor the image. The release line of a leg carries the launches it took.

Chrome and Firefox each run in a container the harness starts from an image already built;
WebKit runs as a headless process the Playwright library starts from the build it already holds
on the machine, on every machine alike, and never touches the runtime, an image, a container or
the way across. Every collaborator is handed in, so this module reads no setting and
builds nothing concrete: the composition root builds them. An unexpected error reaches the caller
unchanged, so pytest prints it and nothing turns it into a skip.
"""

from __future__ import annotations

import itertools
from collections.abc import Callable, Iterator
from contextlib import AbstractContextManager, contextmanager
from dataclasses import dataclass
from pathlib import Path
from typing import TypeVar

from tests.e2e.containers import browser_container, find_image, image_name
from tests.e2e.drivers import CHROME as CHROME_BROWSER
from tests.e2e.drivers import FIREFOX as FIREFOX_BROWSER
from tests.e2e.drivers import Drivers
from tests.e2e.failures import NotATrackerAddress, NotOnPage
from tests.e2e.matching import contains_text, has_text
from tests.e2e.pages import BrowserSession, PageLoads, page_opened
from tests.e2e.releases import ReleaseLines
from tests.e2e.runtime import Engine, socket_path
from tests.e2e.starting import Started, start_pressed
from tests.e2e.targets import Target
from tests.e2e.tracker_ports import TrackerPorts, split_address
from tests.e2e.waiting import Clock, wait_until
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


_Found = TypeVar("_Found")
NEW_PAGE = "a new page to replace this one and load completely"


def _quoted(texts: list[str]) -> str:
    return ", ".join(f"'{text}'" for text in texts)


class DrivenBrowser:
    """The one thing a test sees: a started browser, the page it opened, and its release."""

    def __init__(
        self,
        session: BrowserSession,
        *,
        tracker_port: int,
        tracker_ports: TrackerPorts,
        clock: Clock,
        release: str,
    ) -> None:
        self._session = session
        self._tracker_port = tracker_port
        self._tracker_ports = tracker_ports
        self._clock = clock
        self._opened: str | None = None
        self._marks = itertools.count(1)
        self.release = release

    def open(self, path: str) -> None:
        """Open the run's tracker at the path, at its own loopback address."""
        self._opened = f"http://127.0.0.1:{self._tracker_port}{path}"
        self._session.open(self._opened)

    def go(self, address: str) -> None:
        """Open the address, which must be at the loopback and the port of a tracker now running."""
        read = split_address(address)
        if read is None or not self._tracker_ports.is_open(read[0]):
            raise NotATrackerAddress(address)
        self._opened = address
        self._session.open(address)

    def page_opened(self) -> bool:
        """True when the browser's document is the address opened, a success, with content."""
        if self._opened is None:
            return False
        return page_opened(self._session.report(), self._opened)

    def reload(self) -> None:
        self._session.reload()

    def address(self) -> str:
        return self._session.address()

    def title(self) -> str:
        return self._session.title()

    def content(self) -> str:
        return self._session.content()

    def count(self, target: Target) -> int:
        return self._session.count(target)

    def texts(self, target: Target) -> list[str]:
        return self._session.texts(target)

    def value(self, target: Target) -> str:
        return self._session.value(target)

    def computed_style(self, target: Target, name: str) -> str:
        return self._session.computed_style(target, name)

    def focused_property(self, name: str) -> object:
        return self._session.focused_property(name)

    def loads(self) -> PageLoads:
        return self._session.loads()

    def fill(self, target: Target, value: str) -> None:
        self._session.fill(target, value)

    def type_keys(self, target: Target, text: str) -> None:
        self._session.type_keys(target, text)

    def press(self, target: Target, key: str) -> None:
        self._session.press(target, key)

    def properties_of(self, target: Target, name: str) -> list[object]:
        """Each match's property of that name, one entry per match in document order."""
        return self._session.dom_properties(target, name)

    def text(self, target: Target) -> str:
        """The one match's text content; `NotOnPage` unless exactly one matches."""
        return self._the_one(target, lambda: self._session.texts(target))

    def rendered_text(self, target: Target) -> str:
        """The one match's rendered text; `NotOnPage` unless exactly one matches."""
        return self._the_one(target, lambda: self._session.rendered_texts(target))

    def property_of(self, target: Target, name: str) -> object:
        """The one match's property of that name; `NotOnPage` unless exactly one matches."""
        return self._the_one(target, lambda: self._session.dom_properties(target, name))

    def attribute(self, target: Target, name: str) -> str | None:
        """The one match's attribute as the markup wrote it; `NotOnPage` unless one matches."""
        self._require_one(target)
        return self._session.dom_attribute(target, name)

    def is_focused(self, target: Target) -> bool:
        """True when the one match is the focused element; `NotOnPage` unless one matches."""
        self._require_one(target)
        return self._session.focused(target)

    def click_to_load(self, target: Target) -> None:
        """Click the one match, then wait for the page it loads to replace this one."""
        mark = self._mark()
        self._session.click(target)
        self._wait_for_new_page(mark)

    def press_to_load(self, target: Target, key: str) -> None:
        """Press the key on the one match, then wait for the page it loads to replace this one."""
        mark = self._mark()
        self._session.press(target, key)
        self._wait_for_new_page(mark)

    def expect_text(self, target: Target, expected: str) -> None:
        self._wait(
            lambda: has_text(self.text(target), expected),
            f"exactly one {target.describe()} to have the text '{expected}'",
        )

    def expect_contains_text(self, target: Target, expected: str) -> None:
        self._wait(
            lambda: contains_text(self.text(target), expected),
            f"exactly one {target.describe()} to have text that contains '{expected}'",
        )

    def expect_no_text(self, target: Target, unexpected: str) -> None:
        self._wait(
            lambda: not contains_text(self.text(target), unexpected),
            f"exactly one {target.describe()} to have text that doesn't contain '{unexpected}'",
        )

    def expect_count(self, target: Target, count: int) -> None:
        described = target.describe()
        expected = (
            f"the page to hold {count}, counting each {described}"
            if count
            else f"the page to hold no {described}"
        )
        self._wait(lambda: self._session.count(target) == count, expected)

    def expect_texts(self, target: Target, expected: list[str]) -> None:
        described = target.describe()
        if not expected:
            words = f"the page to hold no {described}"
        elif len(expected) == 1:
            words = f"the page to hold 1, counting each {described}, with the text '{expected[0]}'"
        else:
            words = (
                f"the page to hold {len(expected)}, counting each {described}, "
                f"with the texts {_quoted(expected)} in that order"
            )

        def holds() -> bool:
            found = self._session.texts(target)
            return len(found) == len(expected) and all(
                has_text(actual, wanted) for actual, wanted in zip(found, expected, strict=True)
            )

        self._wait(holds, words)

    def expect_value(self, target: Target, value: str) -> None:
        words = f"to hold the value '{value}'" if value else "to hold no value"
        self._wait(
            lambda: self._session.value(target) == value, f"exactly one {target.describe()} {words}"
        )

    def expect_focused(self, target: Target) -> None:
        self._wait(
            lambda: self._session.focused(target),
            f"exactly one {target.describe()} to be the focused element",
        )

    def expect_visible(self, target: Target) -> None:
        self._wait(
            lambda: self._session.visible(target),
            f"exactly one {target.describe()} to be visible",
        )

    def expect_description(self, target: Target, expected: str) -> None:
        self._wait(
            lambda: has_text(self._session.description(target), expected),
            f"exactly one {target.describe()} to have the accessible description '{expected}'",
        )

    def _wait(self, condition: Callable[[], bool], expected: str) -> None:
        wait_until(condition, expected, clock=self._clock)

    def _require_one(self, target: Target) -> None:
        found = self._session.count(target)
        if found != 1:
            raise NotOnPage(target.describe(), found)

    def _the_one(self, target: Target, read: Callable[[], list[_Found]]) -> _Found:
        self._require_one(target)
        values = read()
        if len(values) != 1:
            raise NotOnPage(target.describe(), len(values))
        return values[0]

    def _mark(self) -> int:
        mark = next(self._marks)
        self._session.mark_document(mark)
        return mark

    def _wait_for_new_page(self, mark: int) -> None:
        self._wait(lambda: self._session.document_replaced(mark), NEW_PAGE)


@contextmanager
def _driving(
    started: Started,
    releases: ReleaseLines,
    leg: Leg,
    tracker_port: int,
    tracker_ports: TrackerPorts,
    clock: Clock,
) -> Iterator[DrivenBrowser]:
    """Record the leg's release once its start press has reached, yield it, close the session."""
    session = started.session
    try:
        release = session.release()
        releases.record(leg.name, release, started.launches)
        yield DrivenBrowser(
            session,
            tracker_port=tracker_port,
            tracker_ports=tracker_ports,
            clock=clock,
            release=release,
        )
    finally:
        session.close()


@contextmanager
def drive_in_container(
    leg: ContainerLeg,
    *,
    docker_host: str | None,
    open_engine: Callable[[Path], Engine],
    definition_text: str,
    way_across: Callable[[TrackerPorts], AbstractContextManager[int]],
    drivers: Drivers,
    releases: ReleaseLines,
    tracker_port: int,
    tracker_ports: TrackerPorts,
    clock: Clock,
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
        way_across(tracker_ports) as proxy_port,
        browser_container(
            engine,
            image_id=image_id,
            command=leg.command,
            driver_port=leg.driver_port,
            browser=leg.name,
        ) as container,
    ):
        started = start_pressed(
            lambda: drivers.remote(
                browser=leg.name, driver_address=container.driver_address, proxy_port=proxy_port
            ),
            browser=leg.name,
            clock=clock,
        )
        with _driving(started, releases, leg, tracker_port, tracker_ports, clock) as browser:
            yield browser


@contextmanager
def drive_webkit(
    *,
    webkit: WebKit,
    releases: ReleaseLines,
    tracker_port: int,
    tracker_ports: TrackerPorts,
    clock: Clock,
) -> Iterator[DrivenBrowser]:
    """Start WebKit through its adapter and the start press; the runtime and drivers are untouched."""
    started = start_pressed(webkit.start, browser=WEBKIT_BROWSER, clock=clock)
    with _driving(started, releases, WEBKIT, tracker_port, tracker_ports, clock) as browser:
        yield browser

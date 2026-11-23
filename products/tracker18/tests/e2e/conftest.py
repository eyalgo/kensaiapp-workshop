"""The end-to-end composition root: the one place a concrete collaborator is built.

Serves SRS NFR-11 and acceptance criterion AC-2. NFDR QC-74 keeps the harness behind its own
seams, QC-82 has no leg skipped for what the machine lacks, QC-86 has a browser open the tracker
at its own loopback address, and QC-88 has the run reach one container runtime through one socket.

This module reads `DOCKER_HOST` and `PLAYWRIGHT_BROWSERS_PATH`, and the installed `playwright`
release, and nothing else does. It reads no operating system: the three legs run on every machine.
It builds the runtime's adapter, the Selenium adapter with Selenium's own constructor, and the
WebKit adapter with Playwright's entry point and the existence check, each taken from its adapter so
that no module but the adapters imports either library, and the process-start call, and it reads
each container leg's build definition when that leg starts. It holds the run's tracker
(`runs_tracker`), the registry of the ports of the trackers the run started, the clock, a test's own
trackers (`trackers`, `location` and `tracker`), and the `browser` fixture, which is
session-scoped and takes one parameter for each leg. pytest finishes
one parameter's instance before it sets up the next, so one browser runs at a time and WebKit runs
alone. A leg that cannot start raises in that fixture's setup, so each of its tests errors with
the message, and the next leg starts fresh. Nothing here catches an error into a skip.

The release lines are bound here: their fixture and their summary hook.
"""

from __future__ import annotations

import importlib.metadata
import os
import subprocess
import sys
import urllib.request
from collections.abc import Iterator
from pathlib import Path

import pytest

from tests.e2e.drivers import Drivers, Remote
from tests.e2e.legs import (
    LEGS,
    ContainerLeg,
    DrivenBrowser,
    Leg,
    drive_in_container,
    drive_webkit,
)
from tests.e2e.releases import (  # noqa: F401
    RELEASE_LINES_KEY,
    ReleaseLines,
    pytest_terminal_summary,
    release_lines,
)
from tests.e2e.runtime import Engine
from tests.e2e.tracker import RunningTracker, StartedTracker, Trackers, running_tracker
from tests.e2e.tracker_ports import TrackerPorts, loopback_port
from tests.e2e.waiting import Clock
from tests.e2e.way_across import way_across
from tests.e2e.webkit import PLAYWRIGHT_DISTRIBUTION, WebKit, sync_playwright

PRODUCT_ROOT = Path(__file__).resolve().parents[2]
DOCKER_HOST_SETTING = "DOCKER_HOST"
BROWSERS_PATH_SETTING = "PLAYWRIGHT_BROWSERS_PATH"


@pytest.fixture(scope="session")
def tracker_ports() -> TrackerPorts:
    """The registry of the ports of the trackers the run started."""
    return TrackerPorts()


@pytest.fixture(scope="session")
def clock() -> Clock:
    """The real clock the bounded waits read."""
    return Clock()


@pytest.fixture(scope="session")
def runs_tracker(
    tmp_path_factory: pytest.TempPathFactory, tracker_ports: TrackerPorts
) -> Iterator[RunningTracker]:
    """The run's own tracker, with its saved data in the run's temporary folder."""
    location = tmp_path_factory.mktemp("tracker") / "data"
    with running_tracker(
        launch=subprocess.Popen,
        python=sys.executable,
        product_root=PRODUCT_ROOT,
        location=location,
    ) as running:
        tracker_ports.open(running.port)
        try:
            yield running
        finally:
            tracker_ports.close(running.port)


@pytest.fixture
def trackers(tracker_ports: TrackerPorts) -> Iterator[Trackers]:
    """The starter of a test's own trackers; each one still running stops when the test ends."""
    starter = Trackers(
        launch=subprocess.Popen,
        python=sys.executable,
        product_root=PRODUCT_ROOT,
        ports=tracker_ports,
        probe_port=loopback_port,
    )
    try:
        yield starter
    finally:
        starter.stop_all()


@pytest.fixture
def location(tmp_path: Path) -> Path:
    """Where a test's own tracker keeps its saved data."""
    return tmp_path / "data"


@pytest.fixture
def tracker(trackers: Trackers, location: Path) -> StartedTracker:
    """A tracker of the test's own, started over its location."""
    return trackers.start(location)


@pytest.fixture(scope="session", params=LEGS, ids=lambda leg: leg.test_id)
def browser(
    request: pytest.FixtureRequest,
    runs_tracker: RunningTracker,
    tracker_ports: TrackerPorts,
    clock: Clock,
) -> Iterator[DrivenBrowser]:
    """The browser of one leg, started and ready to open the run's tracker."""
    leg: Leg = request.param
    releases = request.config.stash.setdefault(RELEASE_LINES_KEY, ReleaseLines())
    drivers = Drivers(remote=Remote, open_url=urllib.request.urlopen)
    if isinstance(leg, ContainerLeg):
        docker_host = os.environ.get(DOCKER_HOST_SETTING)
        starting = drive_in_container(
            leg,
            docker_host=docker_host,
            open_engine=lambda socket: Engine(socket, docker_host_set=bool(docker_host)),
            definition_text=(PRODUCT_ROOT / leg.definition).read_text(encoding="utf-8"),
            way_across=way_across,
            drivers=drivers,
            releases=releases,
            tracker_port=runs_tracker.port,
            tracker_ports=tracker_ports,
            clock=clock,
        )
    else:
        webkit = WebKit(
            start_playwright=sync_playwright,
            build_present=Path.exists,
            library_release=importlib.metadata.version(PLAYWRIGHT_DISTRIBUTION),
            browsers_path_set=bool(os.environ.get(BROWSERS_PATH_SETTING)),
        )
        starting = drive_webkit(
            webkit=webkit,
            releases=releases,
            tracker_port=runs_tracker.port,
            tracker_ports=tracker_ports,
            clock=clock,
        )
    with starting as driven:
        yield driven

"""The end-to-end composition root: the one place a concrete collaborator is built.

Serves SRS NFR-11 and acceptance criterion AC-2. NFDR QC-74 keeps the harness behind its own
seams, QC-82 has no leg skipped for what the machine lacks, QC-86 has a browser open the tracker
at its own loopback address, and QC-88 has the run reach one container runtime through one socket.

This module reads `DOCKER_HOST` and the platform, and nothing else does. It builds the runtime's
adapter, the Selenium adapter with Selenium's own constructors, which it takes from that adapter so
that no module but the adapter imports Selenium, and the process-start call, and it
reads each leg's build definition when that leg starts. It holds the run's one tracker, and the
`browser` fixture, which is session-scoped and takes one parameter for each leg. pytest finishes
one parameter's instance before it sets up the next, so one browser runs at a time and Safari runs
alone. A leg that cannot start raises in that fixture's setup, so each of its tests errors with
the message, and the next leg starts fresh. Nothing here catches an error into a skip.

The release lines are bound here: their fixture and their summary hook.
"""

from __future__ import annotations

import os
import subprocess
import sys
import urllib.request
from collections.abc import Iterator
from pathlib import Path

import pytest

from tests.e2e.drivers import Drivers, Remote, Safari, Service
from tests.e2e.legs import (
    ContainerLeg,
    DrivenBrowser,
    Leg,
    drive_in_container,
    drive_safari,
    legs_for,
)
from tests.e2e.releases import (  # noqa: F401
    RELEASE_LINES_KEY,
    ReleaseLines,
    pytest_terminal_summary,
    release_lines,
)
from tests.e2e.runtime import Engine
from tests.e2e.tracker import RunningTracker, running_tracker
from tests.e2e.way_across import way_across

PRODUCT_ROOT = Path(__file__).resolve().parents[2]
DOCKER_HOST_SETTING = "DOCKER_HOST"
MAC_PLATFORM = "darwin"
LEGS = legs_for(on_mac=sys.platform == MAC_PLATFORM)


@pytest.fixture(scope="session")
def tracker(tmp_path_factory: pytest.TempPathFactory) -> Iterator[RunningTracker]:
    """The run's own tracker, with its saved data in the run's temporary folder."""
    location = tmp_path_factory.mktemp("tracker") / "data"
    with running_tracker(
        launch=subprocess.Popen,
        python=sys.executable,
        product_root=PRODUCT_ROOT,
        location=location,
    ) as running:
        yield running


@pytest.fixture(scope="session", params=LEGS, ids=lambda leg: leg.test_id)
def browser(request: pytest.FixtureRequest, tracker: RunningTracker) -> Iterator[DrivenBrowser]:
    """The browser of one leg, started and ready to open the run's tracker."""
    leg: Leg = request.param
    releases = request.config.stash.setdefault(RELEASE_LINES_KEY, ReleaseLines())
    drivers = Drivers(
        remote=Remote, safari=Safari, service=Service, open_url=urllib.request.urlopen
    )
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
            tracker_port=tracker.port,
        )
    else:
        starting = drive_safari(drivers=drivers, releases=releases, tracker_port=tracker.port)
    with starting as driven:
        yield driven

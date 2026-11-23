"""Integration tests of the end-to-end run's own tracker (layer 2), through real child processes.

Checks SRS NFR-11 (the end-to-end run drives each of the three browsers) and acceptance criterion
AC-2 (the suite's end-to-end layer). NFDR QC-74 (the harness is replaceable behind its own seams)
and QC-86 (a browser opens the tracker at its own loopback address) are the rules: the run starts a
tracker of its own on a port it did not choose, with saved data inside the test's own folder, and
stops it when the block ends, so no run touches the tracker an operator runs on its usual port.

Each tracker is a real child process started the way the harness starts it, and every wait the
harness makes has a deadline, so a tracker that never starts fails the test instead of hanging it.
"""

from __future__ import annotations

import http.client
import subprocess
import sys
from pathlib import Path

import pytest

import main
from tests.e2e.failures import TrackerDidNotStart
from tests.e2e.tracker import running_tracker
from tests.e2e.tracker_ports import loopback_port

PRODUCT_ROOT = Path(main.__file__).resolve().parent
OPERATORS_PORT = 8018
REQUEST_TIMEOUT_SECONDS = 10
ANOTHER_TRACKER = "another tracker is already running"


class Launches:
    """The process-start collaborator the harness is handed: real, and remembered for the test."""

    def __init__(self) -> None:
        self.processes: list[subprocess.Popen[bytes]] = []

    def __call__(self, *arguments: object, **options: object) -> subprocess.Popen[bytes]:
        started = subprocess.Popen(*arguments, **options)  # type: ignore[call-overload]
        self.processes.append(started)
        return started

    def close(self) -> None:
        for process in self.processes:
            if process.poll() is None:
                process.kill()
            process.communicate()


@pytest.fixture
def launches():
    made = Launches()
    yield made
    made.close()


def started(launches: Launches, location: Path):
    return running_tracker(
        launch=launches,
        python=sys.executable,
        product_root=PRODUCT_ROOT,
        location=location,
    )


def get_root(port: int) -> int:
    connection = http.client.HTTPConnection("127.0.0.1", port, timeout=REQUEST_TIMEOUT_SECONDS)
    try:
        connection.request("GET", "/")
        return connection.getresponse().status
    finally:
        connection.close()


def test_the_runs_tracker_answers_on_a_port_that_is_not_8018(launches, tmp_path):
    with started(launches, tmp_path / "data") as tracker:
        assert tracker.port != OPERATORS_PORT
        assert get_root(tracker.port) == 200


def test_the_ready_line_names_a_saved_data_location_inside_the_tests_temporary_folder(
    launches, tmp_path
):
    location = tmp_path / "data"
    with started(launches, location) as tracker:
        assert tracker.ready_line.endswith(f"Saved data is kept at {location}.")
        assert str(tmp_path) in tracker.ready_line


def test_the_tracker_stops_when_the_block_ends(launches, tmp_path):
    with started(launches, tmp_path / "data") as tracker:
        port = tracker.port
    (process,) = launches.processes
    assert process.poll() is not None
    with pytest.raises(OSError):
        get_root(port)


def second_start(launches: Launches, location: Path) -> None:
    with started(launches, location):
        pytest.fail("the second start must not serve")


def test_a_second_start_on_the_same_location_raises_carrying_the_childs_another_tracker_line(
    launches, tmp_path
):
    location = tmp_path / "data"
    with started(launches, location), pytest.raises(TrackerDidNotStart) as raised:
        second_start(launches, location)
    assert ANOTHER_TRACKER in str(raised.value)
    assert ANOTHER_TRACKER in raised.value.output


def test_a_child_that_prints_no_ready_line_raises_carrying_what_it_wrote(launches, tmp_path):
    def silent(_arguments: object, **options: object) -> subprocess.Popen[bytes]:
        return launches([sys.executable, "-c", "print('not ready')"], **options)

    with (
        pytest.raises(TrackerDidNotStart) as raised,
        running_tracker(
            launch=silent, python=sys.executable, product_root=PRODUCT_ROOT, location=tmp_path
        ),
    ):
        pytest.fail("a tracker that is not ready must not serve")
    assert "not ready" in raised.value.output


def test_the_child_listens_on_the_port_it_is_given(launches, tmp_path):
    port = loopback_port()

    def given_the_port(arguments: list[str], **options: object) -> subprocess.Popen[bytes]:
        return launches([*arguments, str(port)], **options)

    with running_tracker(
        launch=given_the_port,
        python=sys.executable,
        product_root=PRODUCT_ROOT,
        location=tmp_path / "data",
    ) as tracker:
        assert tracker.port == port
        assert f"http://127.0.0.1:{port} " in tracker.ready_line
        assert get_root(port) == 200


def test_the_child_started_with_no_port_picks_one_of_its_own(launches, tmp_path):
    with (
        started(launches, tmp_path / "first") as first,
        started(launches, tmp_path / "second") as second,
    ):
        assert first.port != second.port
        assert OPERATORS_PORT not in (first.port, second.port)

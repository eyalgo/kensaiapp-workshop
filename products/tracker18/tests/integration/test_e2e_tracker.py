"""Integration tests of the end-to-end run's own tracker (layer 2), through real child processes.

Checks SRS NFR-11 (the end-to-end run drives each of the three browsers) and acceptance criterion
AC-2 (the suite's end-to-end layer). NFDR QC-74 (the harness is replaceable behind its own seams)
and QC-86 (a browser opens the tracker at its own loopback address) are the rules: the run starts a
tracker of its own on a port it did not choose, with saved data inside the test's own folder, and
stops it when the block ends, so no run touches the tracker an operator runs on its usual port.

Each tracker is a real child process started the way the harness starts it, and every wait the
harness makes has a deadline, so a tracker that never starts fails the test instead of hanging it.

A test's own tracker is started through `Trackers`: a port nobody used before in the run, saved
data at the location the test gives, a registry that knows when its port is open, and a stop that
reports how the tracker ended.
"""

from __future__ import annotations

import http.client
import subprocess
import sys
from pathlib import Path
from unittest.mock import create_autospec

import pytest

import main
from tests.e2e.failures import (
    NoPortForTracker,
    TrackerDidNotStart,
    TrackerDidNotStop,
    TrackerWroteNoFirstLine,
)
from tests.e2e.tracker import STOP_WITHIN_SECONDS, Trackers, running_tracker
from tests.e2e.tracker_ports import LOOPBACK, TrackerPorts, loopback_port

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


READY_START = "The tracker is running. Open "
READY_MIDDLE = " in your browser. Saved data is kept at "
UNREADABLE_START = "The tracker couldn't read its saved data at "
USED_PORT = 41999
IGNORES_SIGINT = (
    "import signal, time\n"
    "signal.signal(signal.SIGINT, signal.SIG_IGN)\n"
    "print('up', flush=True)\n"
    "time.sleep(120)\n"
)
PRINTS_ON_ERROR_STREAM = "import sys\nprint('the program stopped itself', file=sys.stderr)\n"


@pytest.fixture
def ports():
    return TrackerPorts()


def trackers_over(launch, ports: TrackerPorts, probe_port=loopback_port) -> Trackers:
    return Trackers(
        launch=launch,
        python=sys.executable,
        product_root=PRODUCT_ROOT,
        ports=ports,
        probe_port=probe_port,
    )


def running_program(launches: Launches, program: str):
    def launch(_arguments: object, **options: object) -> subprocess.Popen[bytes]:
        return launches([sys.executable, "-c", program], **options)

    return launch


@pytest.fixture
def trackers(launches, ports):
    made = trackers_over(launches, ports)
    yield made
    made.stop_all()


def test_a_started_tracker_answers_at_its_address_on_its_own_port_not_8018(trackers, tmp_path):
    tracker = trackers.start(tmp_path / "data")
    assert tracker.port != OPERATORS_PORT
    assert tracker.host == LOOPBACK
    assert tracker.address == f"http://127.0.0.1:{tracker.port}"
    assert get_root(tracker.port) == 200


def test_first_line_is_the_ready_line_naming_the_address_before_the_location_and_saved_file_is_tracker_json_in_the_location(
    trackers, tmp_path
):
    location = tmp_path / "data"
    tracker = trackers.start(location)
    assert tracker.first_line == f"{READY_START}{tracker.address}{READY_MIDDLE}{location}."
    assert tracker.first_line.index(tracker.address) < tracker.first_line.index(str(location))
    assert not tracker.address.endswith("/")
    assert not str(tracker.location).endswith("/")
    assert tracker.location == location
    assert tracker.saved_file == location / "tracker.json"


def test_over_a_damaged_tracker_json_the_start_does_not_raise_and_first_line_is_the_unreadable_data_line(
    trackers, tmp_path
):
    location = tmp_path / "data"
    location.mkdir()
    damaged = location / "tracker.json"
    damaged.write_bytes(b"{ this is not json")
    tracker = trackers.start(location)
    assert tracker.first_line.startswith(f"{UNREADABLE_START}{location}")
    assert damaged.read_bytes() == b"{ this is not json"


def test_stop_returns_status_0_and_an_empty_error_stream_and_closes_the_port_in_the_registry(
    trackers, ports, tmp_path
):
    tracker = trackers.start(tmp_path / "data")
    assert ports.is_open(tracker.port)
    assert tracker.stop() == (0, "")
    assert not ports.is_open(tracker.port)
    assert ports.was_used(tracker.port)
    with pytest.raises(OSError):
        get_root(tracker.port)


def test_a_started_tracker_has_its_port_open_in_the_registry_from_the_first_line(
    trackers, ports, tmp_path
):
    tracker = trackers.start(tmp_path / "data")
    assert ports.is_open(tracker.port)


def test_a_second_tracker_starts_over_the_same_location_after_the_first_stopped(trackers, tmp_path):
    location = tmp_path / "data"
    first = trackers.start(location)
    first.stop()
    second = trackers.start(location)
    assert second.port != first.port
    assert get_root(second.port) == 200


def test_two_trackers_running_together_have_two_ports(trackers, tmp_path):
    first = trackers.start(tmp_path / "first")
    second = trackers.start(tmp_path / "second")
    assert first.port != second.port
    assert get_root(first.port) == get_root(second.port) == 200


def test_stop_all_stops_a_tracker_still_running_and_closes_its_port(trackers, ports, tmp_path):
    tracker = trackers.start(tmp_path / "data")
    trackers.stop_all()
    assert not ports.is_open(tracker.port)
    with pytest.raises(OSError):
        get_root(tracker.port)


def test_stop_all_leaves_a_tracker_that_already_stopped_alone(launches, ports, tmp_path):
    # A second stop of a tracker that ended by itself changes nothing anyone can see, so the
    # tracker here is one that had to be killed: a second stop of it raises again, and only a
    # `stop_all` that leaves it alone ends without raising.
    trackers = trackers_over(running_program(launches, IGNORES_SIGINT), ports)
    tracker = trackers.start(tmp_path / "data")
    with pytest.raises(TrackerDidNotStop):
        tracker.stop()
    ports.open(tracker.port)
    trackers.stop_all()
    assert ports.is_open(tracker.port)


def test_a_tracker_that_was_stopped_gives_the_same_answer_when_stopped_again(trackers, tmp_path):
    tracker = trackers.start(tmp_path / "data")
    assert tracker.stop() == tracker.stop() == (0, "")


def test_with_the_probe_answering_8018_then_a_used_port_then_a_free_one_the_tracker_listens_on_the_free_one(
    launches, ports, tmp_path
):
    ports.open(USED_PORT)
    ports.close(USED_PORT)
    free = loopback_port()
    probe_port = create_autospec(loopback_port, side_effect=[OPERATORS_PORT, USED_PORT, free])
    trackers = trackers_over(launches, ports, probe_port)
    try:
        tracker = trackers.start(tmp_path / "data")
        assert tracker.port == free
        assert get_root(free) == 200
        assert probe_port.call_count == 3
    finally:
        trackers.stop_all()


def test_with_the_probe_answering_only_8018_no_port_for_tracker_is_raised_and_no_child_starts(
    ports, tmp_path
):
    launch = create_autospec(subprocess.Popen, spec_set=True)
    probe_port = create_autospec(loopback_port, return_value=OPERATORS_PORT)
    trackers = trackers_over(launch, ports, probe_port)
    with pytest.raises(NoPortForTracker):
        trackers.start(tmp_path / "data")
    launch.assert_not_called()
    assert probe_port.call_count > 1


def test_a_child_that_writes_no_line_raises_tracker_wrote_no_first_line_carrying_what_it_wrote(
    launches, ports, tmp_path
):
    trackers = trackers_over(running_program(launches, PRINTS_ON_ERROR_STREAM), ports)
    with pytest.raises(TrackerWroteNoFirstLine) as raised:
        trackers.start(tmp_path / "data")
    assert "the program stopped itself" in raised.value.output
    assert "the program stopped itself" in str(raised.value)


def test_a_child_that_writes_no_line_leaves_no_port_open_in_the_registry(launches, ports, tmp_path):
    probe_port = create_autospec(loopback_port, return_value=USED_PORT + 1)
    trackers = trackers_over(running_program(launches, PRINTS_ON_ERROR_STREAM), ports, probe_port)
    with pytest.raises(TrackerWroteNoFirstLine):
        trackers.start(tmp_path / "data")
    assert not ports.is_open(USED_PORT + 1)


def test_a_program_that_prints_a_first_line_and_ignores_sigint_makes_stop_raise_tracker_did_not_stop_once_the_bound_has_passed(
    launches, ports, tmp_path
):
    trackers = trackers_over(running_program(launches, IGNORES_SIGINT), ports)
    tracker = trackers.start(tmp_path / "data")
    assert tracker.first_line == "up"
    with pytest.raises(TrackerDidNotStop) as raised:
        tracker.stop()
    assert raised.value.address == tracker.address
    assert raised.value.seconds == STOP_WITHIN_SECONDS
    (process,) = launches.processes
    assert process.poll() is not None
    assert not ports.is_open(tracker.port)
    trackers.stop_all()

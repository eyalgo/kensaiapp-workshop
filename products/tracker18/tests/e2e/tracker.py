"""The end-to-end run's trackers: the run's own, and a test's own, each a child process.

Serves SRS NFR-11 and acceptance criterion AC-2. NFDR QC-86 has a browser open the tracker at its
own loopback address, and the run never uses the operator's usual port or saved data. The run's own
tracker is started as a child that picks a free port, prints the line that says where it is, and
keeps its saved data at the location the run hands it, and it is stopped when the run ends. A
test's own tracker is started by `Trackers` on a port nobody used before in the run, over a
location the test chooses, and its port is in the registry of ports from its first line until it
stops, which is what lets a browser reach it and nothing else. Every wait has a deadline, so a
child that never prints its line fails the run instead of hanging it. The process-start
collaborator, the interpreter path and the port probe are handed in.
"""

from __future__ import annotations

import os
import re
import select
import signal
import subprocess
import time
from collections.abc import Callable, Iterator
from contextlib import contextmanager
from dataclasses import dataclass
from pathlib import Path

from tests.e2e.failures import (
    NoPortForTracker,
    TrackerDidNotStart,
    TrackerDidNotStop,
    TrackerWroteNoFirstLine,
)
from tests.e2e.tracker_ports import LOOPBACK, OPERATORS_PORT, TrackerPorts

CHILD_MODULE = "tests.e2e.tracker_child"
READY_LINE = re.compile(
    r"The tracker is running\. Open http://127\.0\.0\.1:(?P<port>[0-9]+) in your browser\. "
    r"Saved data is kept at .+\."
)
READY_WITHIN_SECONDS = 30.0
STOP_WITHIN_SECONDS = 10.0
POLL_SECONDS = 0.2
READ_BYTES = 4096
PORT_TRIES = 20
SAVED_FILE_NAME = "tracker.json"


@dataclass(frozen=True)
class RunningTracker:
    """A tracker of the run's own: the port it serves on and the line it said it was ready with."""

    port: int
    ready_line: str


def _decoded(raw: bytes) -> str:
    return raw.decode("utf-8", errors="replace")


def _first_line(process: subprocess.Popen[bytes]) -> tuple[bytes, bool]:
    """What the child wrote up to its first line, and whether that line is complete."""
    assert process.stdout is not None
    descriptor = process.stdout.fileno()
    end = time.monotonic() + READY_WITHIN_SECONDS
    written = b""
    while b"\n" not in written and time.monotonic() < end:
        if not select.select([descriptor], [], [], POLL_SECONDS)[0]:
            continue
        chunk = os.read(descriptor, READ_BYTES)
        if not chunk:
            return written, False
        written += chunk
    return written, b"\n" in written


@dataclass(frozen=True)
class _Ended:
    """What a child wrote on each stream once it ended, and whether it had to be killed."""

    output: bytes
    errors: bytes
    killed: bool


def _end(process: subprocess.Popen[bytes], signal_number: int) -> _Ended:
    """Send the signal, wait within a bound, kill when the bound passes; what the child wrote."""
    if process.poll() is None:
        process.send_signal(signal_number)
    killed = False
    try:
        output, errors = process.communicate(timeout=STOP_WITHIN_SECONDS)
    except subprocess.TimeoutExpired:
        killed = True
        process.kill()
        output, errors = process.communicate()
    return _Ended(output or b"", errors or b"", killed)


class StartedTracker:
    """One test's own tracker: where it listens, what it said first, and how to stop it."""

    def __init__(
        self,
        *,
        process: subprocess.Popen[bytes],
        port: int,
        location: Path,
        first_line: str,
        ports: TrackerPorts,
    ) -> None:
        self._process = process
        self._ports = ports
        self._ended: _Ended | None = None
        self.port = port
        self.location = location
        self.first_line = first_line

    @property
    def host(self) -> str:
        """The loopback host the tracker listens on."""
        return LOOPBACK

    @property
    def address(self) -> str:
        """The tracker's address, with no slash at its end."""
        return f"http://127.0.0.1:{self.port}"

    @property
    def saved_file(self) -> Path:
        """The file the tracker keeps its saved data in."""
        return self.location / SAVED_FILE_NAME

    @property
    def stopped(self) -> bool:
        """True once `stop` has ended the tracker, however it ended."""
        return self._ended is not None

    def stop(self) -> tuple[int, str]:
        """Send SIGINT; the exit status and what the tracker wrote to its error stream.

        The port is closed in the registry however the tracker ended. Raises `TrackerDidNotStop`,
        after the kill, when the tracker was still running once the bound had passed.
        """
        if self._ended is None:
            try:
                self._ended = _end(self._process, signal.SIGINT)
            finally:
                self._ports.close(self.port)
        if self._ended.killed:
            raise TrackerDidNotStop(self.address, STOP_WITHIN_SECONDS)
        return self._process.returncode, _decoded(self._ended.errors)


class Trackers:
    """The trackers a test starts for itself, each on a port of its own, and the stop of them all."""

    def __init__(
        self,
        *,
        launch: Callable[..., subprocess.Popen[bytes]],
        python: str,
        product_root: Path,
        ports: TrackerPorts,
        probe_port: Callable[[], int],
    ) -> None:
        self._launch = launch
        self._python = python
        self._product_root = product_root
        self._ports = ports
        self._probe_port = probe_port
        self._started: list[StartedTracker] = []

    def start(self, location: Path) -> StartedTracker:
        """Start a tracker over the location on a port nobody used before; give it once it speaks.

        Raises `NoPortForTracker`, with no child started, when every port the probe offered was
        the operator's or one already used. Raises `TrackerWroteNoFirstLine`, carrying what the
        child wrote, when it ends or writes no whole first line within the bound.
        """
        port = self._unused_port()
        process = self._launch(
            [self._python, "-B", "-m", CHILD_MODULE, str(location), str(port)],
            cwd=self._product_root,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
        )
        written, complete = _first_line(process)
        if not complete:
            ended = _end(process, signal.SIGKILL)
            raise TrackerWroteNoFirstLine(_decoded(written + ended.output + ended.errors))
        first_line = _decoded(written).split("\n", 1)[0].rstrip("\r")
        self._ports.open(port)
        tracker = StartedTracker(
            process=process, port=port, location=location, first_line=first_line, ports=self._ports
        )
        self._started.append(tracker)
        return tracker

    def stop_all(self) -> None:
        """Stop every tracker this started that is still running, and leave the others alone.

        Every one is stopped before the first `TrackerDidNotStop` is raised.
        """
        failure: TrackerDidNotStop | None = None
        for tracker in self._started:
            if tracker.stopped:
                continue
            try:
                tracker.stop()
            except TrackerDidNotStop as error:
                failure = failure or error
        if failure is not None:
            raise failure

    def _unused_port(self) -> int:
        for _ in range(PORT_TRIES):
            port = self._probe_port()
            if port != OPERATORS_PORT and not self._ports.was_used(port):
                return port
        raise NoPortForTracker()


@contextmanager
def running_tracker(
    *,
    launch: Callable[..., subprocess.Popen[bytes]],
    python: str,
    product_root: Path,
    location: Path,
) -> Iterator[RunningTracker]:
    """Start the run's tracker at the location; yield it once ready; stop it when the block ends.

    Raises `TrackerDidNotStart`, carrying what the child wrote, when the child ends or writes
    no ready line within the bound.
    """
    process = launch(
        [python, "-B", "-m", CHILD_MODULE, str(location)],
        cwd=product_root,
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
    )
    written, complete = _first_line(process)
    found = READY_LINE.fullmatch(_decoded(written).rstrip("\r\n")) if complete else None
    if found is None:
        output = _decoded(written + _end(process, signal.SIGKILL).output)
        raise TrackerDidNotStart(output)
    try:
        yield RunningTracker(int(found.group("port")), _decoded(written).rstrip("\r\n"))
    finally:
        _end(process, signal.SIGINT)

"""The end-to-end run's own tracker: started as a child process, read for its port, stopped on exit.

Serves SRS NFR-11 and acceptance criterion AC-2. NFDR QC-86 has a browser open the tracker at its
own loopback address, and the run never uses the operator's usual port or saved data: the child
picks a free port, prints the line that says where it is, and keeps its saved data at the location
the run hands it. Every wait has a deadline, so a child that never prints its line fails the run
instead of hanging it. The process-start collaborator and the interpreter path are handed in.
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

from tests.e2e.failures import TrackerDidNotStart

CHILD_MODULE = "tests.e2e.tracker_child"
READY_LINE = re.compile(
    r"The tracker is running\. Open http://127\.0\.0\.1:(?P<port>[0-9]+) in your browser\. "
    r"Saved data is kept at .+\."
)
READY_WITHIN_SECONDS = 30.0
STOP_WITHIN_SECONDS = 10.0
POLL_SECONDS = 0.2
READ_BYTES = 4096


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


def _end(process: subprocess.Popen[bytes], signal_number: int) -> bytes:
    """Send the signal, wait within a bound, kill when the bound passes; what the child wrote."""
    if process.poll() is None:
        process.send_signal(signal_number)
    try:
        leftover, _ = process.communicate(timeout=STOP_WITHIN_SECONDS)
    except subprocess.TimeoutExpired:
        process.kill()
        leftover, _ = process.communicate()
    return leftover or b""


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
        output = _decoded(written + _end(process, signal.SIGKILL))
        raise TrackerDidNotStart(output)
    try:
        yield RunningTracker(int(found.group("port")), _decoded(written).rstrip("\r\n"))
    finally:
        _end(process, signal.SIGINT)

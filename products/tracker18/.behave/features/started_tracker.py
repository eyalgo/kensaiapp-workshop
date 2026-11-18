"""The tracker, started as its operator starts it: `python3 main.py` run from the tracker's own
folder, then stopped with Ctrl-C, as the operator stops it.

A scenario's tracker runs from a copy of that folder made with no saved data in it, so it starts on
no saved data and never reads or writes the saved data of the folder it was copied from. Python's
standard library only.
"""

from __future__ import annotations

import os
import queue
import shutil
import signal
import subprocess
import sys
import tempfile
import threading
from collections.abc import Iterable
from dataclasses import dataclass
from pathlib import Path

# features/ -> .behave/ -> the tracker's folder, the one that holds main.py.
TRACKER_FOLDER = Path(__file__).resolve().parent.parent.parent
# What the copy leaves out: the saved data, the scenarios, the tests, the documents, and what a run
# leaves behind.
LEFT_OUT = ("data", ".behave", "tests", "docs", ".venv", "__pycache__", ".*_cache")
SAVED_DATA_FOLDER = "data"
SAVED_DATA_FILE = "tracker.json"
NOT_SAVED_DATA = "This file is not the tracker's saved data.\n"
FIRST_LINE_TIMEOUT_SECONDS = 30
STOP_TIMEOUT_SECONDS = 10
END_OF_OUTPUT = ""


def copy_of_the_tracker_folder() -> Path:
    """A fresh copy of the tracker's folder, with no saved data, in a scratch folder of its own."""
    scratch = Path(tempfile.mkdtemp(prefix="tracker-scenario-"))
    folder = scratch / "tracker"
    shutil.copytree(TRACKER_FOLDER, folder, ignore=shutil.ignore_patterns(*LEFT_OUT))
    return folder


def remove_copy(folder: Path) -> None:
    """Remove the copy and the scratch folder that holds it."""
    shutil.rmtree(folder.parent, ignore_errors=True)


def put_unreadable_saved_data(folder: Path) -> None:
    """Leave a saved-data file in the copy that holds no saved data the tracker can read."""
    saved = folder / SAVED_DATA_FOLDER
    saved.mkdir()
    (saved / SAVED_DATA_FILE).write_text(NOT_SAVED_DATA, encoding="utf-8")


def _read_into(stream: Iterable[str], lines: queue.Queue[str]) -> None:
    for line in stream:
        lines.put(line.rstrip("\n"))
    lines.put(END_OF_OUTPUT)


def _collect_into(stream: Iterable[str], lines: list[str]) -> None:
    for line in stream:
        lines.append(line.rstrip("\n"))


@dataclass
class RunningTracker:
    process: subprocess.Popen[str]
    errors: list[str]
    error_reader: threading.Thread

    def stop(self) -> None:
        """Press Ctrl-C, as the operator stops it, and wait for the tracker to end. A tracker that
        has not ended by then is killed, so a scenario never leaves one running."""
        if self.process.poll() is None:
            self.process.send_signal(signal.SIGINT)
            try:
                self.process.wait(timeout=STOP_TIMEOUT_SECONDS)
            except subprocess.TimeoutExpired:
                self.process.kill()
                self.process.wait()
        self.error_reader.join(timeout=STOP_TIMEOUT_SECONDS)

    def what_it_wrote(self) -> str:
        return (
            f"It ended with status {self.process.returncode}, and wrote on standard error: "
            f"{self.errors!r}"
        )


def start_tracker(folder: Path) -> RunningTracker:
    """Run `python3 main.py` in the folder, and give the tracker back once it has written its first
    line on standard output and is still running."""
    process = subprocess.Popen(
        [sys.executable, "main.py"],
        cwd=folder,
        env={**os.environ, "PYTHONDONTWRITEBYTECODE": "1"},
        stdin=subprocess.DEVNULL,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
    )
    assert process.stdout is not None
    assert process.stderr is not None
    output: queue.Queue[str] = queue.Queue()
    errors: list[str] = []
    threading.Thread(target=_read_into, args=(process.stdout, output), daemon=True).start()
    error_reader = threading.Thread(
        target=_collect_into, args=(process.stderr, errors), daemon=True
    )
    error_reader.start()
    tracker = RunningTracker(process, errors, error_reader)
    try:
        first = output.get(timeout=FIRST_LINE_TIMEOUT_SECONDS)
    except queue.Empty:
        tracker.stop()
        raise AssertionError(
            f"The tracker wrote nothing within {FIRST_LINE_TIMEOUT_SECONDS} seconds of its start."
        ) from None
    if first == END_OF_OUTPUT:
        process.wait(timeout=STOP_TIMEOUT_SECONDS)
        tracker.stop()
        raise AssertionError(
            f"The tracker ended without writing a line on standard output. {tracker.what_it_wrote()}"
        )
    return tracker

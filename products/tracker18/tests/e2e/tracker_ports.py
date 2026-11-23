"""The registry of the ports of the trackers the end-to-end run started, and how they are read.

Serves SRS NFR-11 and acceptance criterion AC-2. NFDR QC-74 keeps the harness behind its own
seams, and QC-86 has a browser open a tracker at its own loopback address and nothing else. A test
that starts a tracker of its own takes a port nobody used before in the run, so each test has an
origin of its own in a browser the legs share. The registry is what the way across forwards to and
what a driven browser checks an address against, and the way across reads it from its own threads
while a test writes it, so one lock guards it.

`loopback_port` is the one place the machine is asked for a port. It is the adapter: the
composition root hands it in. `split_address` is the one reading of a loopback tracker's address.
"""

from __future__ import annotations

import re
import socket
import threading

LOOPBACK = "127.0.0.1"
OPERATORS_PORT = 8018
ORIGIN_HEAD = "http://127.0.0.1:"
HIGHEST_PORT = 65535
_AFTER_HEAD = re.compile(r"(?P<port>[0-9]+)(?P<rest>(?:[/?].*)?)", re.DOTALL)


class TrackerPorts:
    """The ports of the trackers the run started: which are open now, and which were ever used."""

    def __init__(self) -> None:
        self._guard = threading.Lock()
        self._open: set[int] = set()
        self._used: set[int] = set()

    def open(self, port: int) -> None:
        """Record that a tracker listens on the port. The port stays used for the whole run."""
        with self._guard:
            self._open.add(port)
            self._used.add(port)

    def close(self, port: int) -> None:
        """Record that no tracker listens on the port any more."""
        with self._guard:
            self._open.discard(port)

    def is_open(self, port: int) -> bool:
        """True while a tracker the run started listens on the port."""
        with self._guard:
            return port in self._open

    def was_used(self, port: int) -> bool:
        """True once a tracker the run started has listened on the port, open or closed."""
        with self._guard:
            return port in self._used


def loopback_port() -> int:
    """A port the machine reports free on the loopback at the moment it is asked."""
    with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as probe:
        probe.bind((LOOPBACK, 0))
        return int(probe.getsockname()[1])


def split_address(address: str) -> tuple[int, str] | None:
    """The port of a loopback tracker's address and what follows its origin; None for any other.

    The address begins `http://127.0.0.1:`, then digits, then nothing, or `/…`, or `?…`.
    """
    if not address.startswith(ORIGIN_HEAD):
        return None
    found = _AFTER_HEAD.fullmatch(address[len(ORIGIN_HEAD) :])
    if found is None:
        return None
    port = int(found.group("port"))
    if port > HIGHEST_PORT:
        return None
    return port, found.group("rest")

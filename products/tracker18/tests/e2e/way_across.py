"""The way across: the forwarding proxy that lets a browser in a container open the tracker.

Serves SRS NFR-11 and acceptance criterion AC-2. NFDR QC-86 has the browser open the tracker at
its own loopback address, and the tracker see the request as one from the loopback, with the
`Host` the browser wrote. ADR-0008 records why the browser is told to proxy loopback too, and
reaches the machine through the runtime's own name for it. The proxy is run on the machine's
loopback, forwards to any tracker port open in the registry it is given when the request arrives,
and answers every other target with a refusal that carries no body, so a run opens nothing beyond
a tracker it started.

A browser sends a proxy the request line in absolute form, and the tracker's router reads only
origin form. The proxy rewrites that line, drops `Proxy-Connection`, and sets `Connection: close`,
so one connection carries one request and no later request goes by un-rewritten. Every other byte
passes through unchanged.
"""

from __future__ import annotations

import select
import socket
import socketserver
import threading
from collections.abc import Iterator
from contextlib import contextmanager

from tests.e2e.tracker_ports import LOOPBACK, TrackerPorts, split_address

HOST_IN_CONTAINER = "host.containers.internal"
SOCKET_TIMEOUT_SECONDS = 30.0
RELAY_POLL_SECONDS = 0.5
SERVE_POLL_SECONDS = 0.05
RELAY_CHUNK_BYTES = 65536
HEAD_LIMIT_BYTES = 65536
HEAD_END = b"\r\n\r\n"
LINE_END = b"\r\n"
REFUSAL = b"HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
DROPPED_HEADERS = (b"proxy-connection", b"connection")
CLOSE_HEADER = b"Connection: close"


class _Proxy(socketserver.ThreadingTCPServer):
    """A loopback listener that remembers its open connections, so the block's exit can end them."""

    daemon_threads = True
    allow_reuse_address = True

    def __init__(self, ports: TrackerPorts) -> None:
        self.ports = ports
        self.open_sockets: set[socket.socket] = set()
        self.guard = threading.Lock()
        super().__init__((LOOPBACK, 0), _Forward)

    def remember(self, connection: socket.socket) -> None:
        with self.guard:
            self.open_sockets.add(connection)

    def forget(self, connection: socket.socket) -> None:
        with self.guard:
            self.open_sockets.discard(connection)

    def close_every_connection(self) -> None:
        with self.guard:
            remaining = list(self.open_sockets)
        for connection in remaining:
            try:
                connection.shutdown(socket.SHUT_RDWR)
            except OSError:
                pass
            connection.close()


def _read_head(connection: socket.socket) -> tuple[bytes, bytes] | None:
    """The request head up to its blank line, and whatever followed it; None if there is none."""
    received = b""
    while HEAD_END not in received:
        if len(received) > HEAD_LIMIT_BYTES:
            return None
        chunk = connection.recv(RELAY_CHUNK_BYTES)
        if not chunk:
            return None
        received += chunk
    head, _, rest = received.partition(HEAD_END)
    return head, rest


def _origin_form(ports: TrackerPorts, target: bytes) -> tuple[int, bytes] | None:
    """The port and the origin-form path of a target at an open tracker; None for any other."""
    try:
        read = split_address(target.decode("ascii"))
    except UnicodeDecodeError:
        return None
    if read is None or not ports.is_open(read[0]):
        return None
    port, rest = read
    path = rest.encode("ascii")
    return port, b"/" + path if path.startswith(b"?") or path == b"" else path


def _rewritten(head: bytes, ports: TrackerPorts) -> tuple[int, bytes] | None:
    """The tracker's port and the head it should see, or None when the target is not an open one."""
    lines = head.split(LINE_END)
    parts = lines[0].split(b" ")
    if len(parts) != 3 or parts[0].upper() == b"CONNECT":
        return None
    found = _origin_form(ports, parts[1])
    if found is None:
        return None
    port, path = found
    kept = [
        line for line in lines[1:] if line.split(b":", 1)[0].strip().lower() not in DROPPED_HEADERS
    ]
    rewritten = LINE_END.join([b" ".join([parts[0], path, parts[2]]), *kept, CLOSE_HEADER])
    return port, rewritten + HEAD_END


def _relay(first: socket.socket, second: socket.socket) -> None:
    """Pass bytes both ways until either side closes or a stalled side outlasts the bound."""
    sockets = [first, second]
    idle = 0.0
    while idle < SOCKET_TIMEOUT_SECONDS:
        readable, _, _ = select.select(sockets, [], [], RELAY_POLL_SECONDS)
        if not readable:
            idle += RELAY_POLL_SECONDS
            continue
        idle = 0.0
        for source in readable:
            chunk = source.recv(RELAY_CHUNK_BYTES)
            if not chunk:
                return
            (second if source is first else first).sendall(chunk)


class _Forward(socketserver.BaseRequestHandler):
    server: _Proxy

    def handle(self) -> None:
        connection = self.request
        connection.settimeout(SOCKET_TIMEOUT_SECONDS)
        self.server.remember(connection)
        try:
            self._serve(connection)
        except OSError:
            return
        finally:
            self.server.forget(connection)

    def _serve(self, connection: socket.socket) -> None:
        read = _read_head(connection)
        forwarded = _rewritten(read[0], self.server.ports) if read else None
        if read is None or forwarded is None:
            connection.sendall(REFUSAL)
            return
        port, rewritten = forwarded
        with socket.create_connection((LOOPBACK, port), timeout=SOCKET_TIMEOUT_SECONDS) as tracker:
            self.server.remember(tracker)
            try:
                tracker.sendall(rewritten + read[1])
                _relay(connection, tracker)
            finally:
                self.server.forget(tracker)


@contextmanager
def way_across(ports: TrackerPorts) -> Iterator[int]:
    """Run the proxy for the trackers open in the registry; yield the proxy's own port.

    The listener and every connection still open close when the block exits, however it exits.
    """
    proxy = _Proxy(ports)
    thread = threading.Thread(
        target=proxy.serve_forever, kwargs={"poll_interval": SERVE_POLL_SECONDS}, daemon=True
    )
    thread.start()
    try:
        yield proxy.server_address[1]
    finally:
        proxy.shutdown()
        proxy.server_close()
        proxy.close_every_connection()
        thread.join(timeout=SOCKET_TIMEOUT_SECONDS)

"""Integration tests of the way across: the forwarding proxy a browser in a container reaches the
tracker through (layer 2), against a real loopback server and real client sockets.

Checks SRS NFR-11 (the end-to-end run drives each of the three browsers) and acceptance criterion
AC-2 (the suite's end-to-end layer). NFDR QC-74 (the harness is replaceable behind its own seams),
QC-86 (a browser opens the tracker at its own loopback address, and the tracker sees the request
as a loopback request) and QC-31 (the tracker refuses a request whose `Host` is not its own
address) are the rules: the request the tracker receives is the one the browser wrote, in origin
form, and the proxy forwards to that one address and answers every other target with a refusal.

The server is a real one on the loopback, started here with the standard library, and each client
writes the request bytes itself, so the form of the request line is the one under test.
"""

from __future__ import annotations

import http.server
import socket
import threading
from collections.abc import Iterator
from contextlib import contextmanager
from dataclasses import dataclass, field

import pytest

from tests.e2e.tracker_ports import TrackerPorts
from tests.e2e.way_across import HOST_IN_CONTAINER, way_across

LOOPBACK = "127.0.0.1"
CLIENT_TIMEOUT_SECONDS = 10
PROXY_HEADERS = ("Proxy-Connection: keep-alive",)
SEC_FETCH_SITE = "Sec-Fetch-Site: same-origin"


@dataclass
class Seen:
    """What the real server received: the request line and the header lines, per request."""

    request_lines: list[str] = field(default_factory=list)
    headers: list[list[str]] = field(default_factory=list)


class Recorder(http.server.BaseHTTPRequestHandler):
    seen: Seen

    def do_GET(self) -> None:
        self.seen.request_lines.append(self.requestline)
        self.seen.headers.append([f"{name}: {value}" for name, value in self.headers.items()])
        body = b"served"
        self.send_response(200)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def log_message(self, format: str, *args: object) -> None:
        return None


@dataclass(frozen=True)
class RunningServer:
    port: int
    seen: Seen


@contextmanager
def serving() -> Iterator[RunningServer]:
    """A recording server on the loopback, stopped when the block ends."""
    seen = Seen()
    handler = type("BoundRecorder", (Recorder,), {"seen": seen})
    listener = http.server.ThreadingHTTPServer((LOOPBACK, 0), handler)
    thread = threading.Thread(
        target=listener.serve_forever, kwargs={"poll_interval": 0.05}, daemon=True
    )
    thread.start()
    try:
        yield RunningServer(listener.server_address[1], seen)
    finally:
        listener.shutdown()
        listener.server_close()
        thread.join(timeout=CLIENT_TIMEOUT_SECONDS)


@pytest.fixture
def server() -> Iterator[RunningServer]:
    with serving() as running:
        yield running


@pytest.fixture
def second_server() -> Iterator[RunningServer]:
    with serving() as running:
        yield running


def opened_at(*ports: int) -> TrackerPorts:
    """A registry with the trackers at the ports given open in it."""
    registry = TrackerPorts()
    for port in ports:
        registry.open(port)
    return registry


def exchange(proxy_port: int, lines: list[str]) -> tuple[str, bytes]:
    """Send the request lines as one head, read until the proxy closes: (status line, body)."""
    request = ("\r\n".join(lines) + "\r\n\r\n").encode("ascii")
    with socket.create_connection((LOOPBACK, proxy_port), timeout=CLIENT_TIMEOUT_SECONDS) as client:
        client.sendall(request)
        received = b""
        while chunk := client.recv(4096):
            received += chunk
    head, _, body = received.partition(b"\r\n\r\n")
    return head.split(b"\r\n", 1)[0].decode("ascii"), body


def test_the_runtimes_name_for_the_host_is_the_one_podman_gives():
    assert HOST_IN_CONTAINER == "host.containers.internal"


def test_an_absolute_form_request_for_the_allowed_origin_reaches_the_server_in_origin_form(server):
    with way_across(opened_at(server.port)) as proxy_port:
        status, body = exchange(
            proxy_port,
            [
                f"GET http://{LOOPBACK}:{server.port}/page?x=1 HTTP/1.1",
                f"Host: {LOOPBACK}:{server.port}",
            ],
        )
    assert status == "HTTP/1.0 200 OK"
    assert body == b"served"
    assert server.seen.request_lines == ["GET /page?x=1 HTTP/1.1"]


def test_an_absolute_form_request_with_no_path_reaches_the_server_as_the_root(server):
    with way_across(opened_at(server.port)) as proxy_port:
        exchange(proxy_port, [f"GET http://{LOOPBACK}:{server.port} HTTP/1.1"])
    assert server.seen.request_lines == ["GET / HTTP/1.1"]


def test_host_and_sec_fetch_site_reach_the_server_unchanged(server):
    host = f"Host: {LOOPBACK}:{server.port}"
    with way_across(opened_at(server.port)) as proxy_port:
        exchange(
            proxy_port,
            [
                f"GET http://{LOOPBACK}:{server.port}/ HTTP/1.1",
                host,
                SEC_FETCH_SITE,
                *PROXY_HEADERS,
            ],
        )
    (headers,) = server.seen.headers
    assert host in headers
    assert SEC_FETCH_SITE in headers
    assert "Connection: close" in headers
    assert not [line for line in headers if line.lower().startswith("proxy-connection")]


def test_a_connection_header_the_browser_wrote_is_replaced_by_close(server):
    with way_across(opened_at(server.port)) as proxy_port:
        exchange(
            proxy_port,
            [
                f"GET http://{LOOPBACK}:{server.port}/ HTTP/1.1",
                f"Host: {LOOPBACK}:{server.port}",
                "Connection: keep-alive",
            ],
        )
    (headers,) = server.seen.headers
    assert [line for line in headers if line.lower().startswith("connection")] == [
        "Connection: close"
    ]


def refused_with_no_body(status: str, body: bytes) -> bool:
    return status.startswith("HTTP/1.1 403") and body == b""


def test_a_request_for_another_port_is_refused_with_no_body_and_the_server_sees_nothing(server):
    with way_across(opened_at(server.port)) as proxy_port:
        status, body = exchange(proxy_port, [f"GET http://{LOOPBACK}:{server.port + 1}/ HTTP/1.1"])
    assert refused_with_no_body(status, body)
    assert server.seen.request_lines == []


def test_a_request_for_another_host_is_refused_with_no_body_and_the_server_sees_nothing(server):
    with way_across(opened_at(server.port)) as proxy_port:
        status, body = exchange(proxy_port, [f"GET http://localhost:{server.port}/ HTTP/1.1"])
    assert refused_with_no_body(status, body)
    assert server.seen.request_lines == []


def test_a_host_that_only_starts_like_the_allowed_origin_is_refused(server):
    with way_across(opened_at(server.port)) as proxy_port:
        status, body = exchange(
            proxy_port, [f"GET http://{LOOPBACK}:{server.port}@elsewhere.invalid/ HTTP/1.1"]
        )
    assert refused_with_no_body(status, body)
    assert server.seen.request_lines == []


def test_a_connect_request_is_refused_with_no_body(server):
    with way_across(opened_at(server.port)) as proxy_port:
        status, body = exchange(proxy_port, [f"CONNECT {LOOPBACK}:{server.port} HTTP/1.1"])
    assert refused_with_no_body(status, body)
    assert server.seen.request_lines == []


def test_leaving_the_block_closes_the_listener(server):
    with way_across(opened_at(server.port)) as proxy_port:
        pass
    with pytest.raises(ConnectionRefusedError):
        socket.create_connection((LOOPBACK, proxy_port), timeout=CLIENT_TIMEOUT_SECONDS)


def test_a_request_for_a_second_open_port_reaches_that_ports_server_with_the_host_the_browser_wrote(
    server, second_server
):
    host = f"Host: {LOOPBACK}:{second_server.port}"
    with way_across(opened_at(server.port, second_server.port)) as proxy_port:
        status, body = exchange(
            proxy_port, [f"GET http://{LOOPBACK}:{second_server.port}/other HTTP/1.1", host]
        )
    assert status == "HTTP/1.0 200 OK"
    assert body == b"served"
    assert second_server.seen.request_lines == ["GET /other HTTP/1.1"]
    assert host in second_server.seen.headers[0]
    assert server.seen.request_lines == []


def test_a_request_for_a_port_closed_in_the_registry_is_refused_with_no_body_and_its_server_sees_nothing(
    server, second_server
):
    registry = opened_at(server.port, second_server.port)
    registry.close(second_server.port)
    with way_across(registry) as proxy_port:
        status, body = exchange(
            proxy_port, [f"GET http://{LOOPBACK}:{second_server.port}/ HTTP/1.1"]
        )
    assert refused_with_no_body(status, body)
    assert second_server.seen.request_lines == []


def test_a_port_opened_after_the_proxy_started_is_forwarded_to(server, second_server):
    registry = opened_at(server.port)
    with way_across(registry) as proxy_port:
        refused = exchange(proxy_port, [f"GET http://{LOOPBACK}:{second_server.port}/ HTTP/1.1"])
        registry.open(second_server.port)
        status, body = exchange(
            proxy_port, [f"GET http://{LOOPBACK}:{second_server.port}/ HTTP/1.1"]
        )
    assert refused_with_no_body(*refused)
    assert status == "HTTP/1.0 200 OK"
    assert body == b"served"
    assert second_server.seen.request_lines == ["GET / HTTP/1.1"]

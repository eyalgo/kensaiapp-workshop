"""Integration tests of the one adapter that speaks to the container runtime (layer 2), against
real `AF_UNIX` sockets the test makes in a short-named folder of its own.

Checks SRS NFR-11 (the end-to-end run drives each of the three browsers) and acceptance criterion
AC-2 (the suite's end-to-end layer). NFDR QC-74 (the harness is replaceable behind its own seams)
and QC-88 (the run reaches one container runtime, through one socket) are the rules: every way the
socket gives no answer raises one failure that names `DOCKER_HOST` and the path tried, and a
request returns what the runtime answered.

The folder is made with `tempfile.mkdtemp`, because a socket path over about a hundred bytes
cannot be connected on either platform, and the test's own temporary folder is longer than that.
"""

from __future__ import annotations

import http.server
import json
import shutil
import socket
import socketserver
import tempfile
import threading
import time
from collections.abc import Callable, Iterator
from pathlib import Path

import pytest
from tests.e2e.runtime import Answer, Engine

from tests.e2e.failures import NoRuntime

SHORT_BOUND_SECONDS = 0.3
SERVE_POLL_SECONDS = 0.05
THREAD_JOIN_SECONDS = 10


@pytest.fixture
def folder() -> Iterator[Path]:
    made = Path(tempfile.mkdtemp(prefix="e2e-"))
    try:
        yield made
    finally:
        shutil.rmtree(made, ignore_errors=True)


def serve(folder: Path, name: str, answers: Callable[[str, bytes], tuple[int, bytes]]):
    """Serve the answers at the named socket in the folder; return the path and what the server saw."""
    seen: list[tuple[str, str, bytes]] = []

    class Handler(http.server.BaseHTTPRequestHandler):
        def do_GET(self) -> None:
            self.reply(b"")

        def do_POST(self) -> None:
            self.reply(self.rfile.read(int(self.headers.get("Content-Length", "0"))))

        def reply(self, received: bytes) -> None:
            seen.append((self.command, self.path, received))
            status, body = answers(self.path, received)
            self.send_response(status)
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)

        def log_message(self, format: str, *args: object) -> None:
            return None

    path = folder / name
    server = socketserver.ThreadingUnixStreamServer(str(path), Handler)
    thread = threading.Thread(
        target=server.serve_forever, kwargs={"poll_interval": SERVE_POLL_SECONDS}, daemon=True
    )
    thread.start()
    return path, seen, server, thread


@pytest.fixture
def serving(folder: Path):
    started: list[tuple[socketserver.BaseServer, threading.Thread]] = []

    def start(answers: Callable[[str, bytes], tuple[int, bytes]], name: str = "s.sock"):
        path, seen, server, thread = serve(folder, name, answers)
        started.append((server, thread))
        return path, seen

    yield start
    for server, thread in started:
        server.shutdown()
        server.server_close()
        thread.join(timeout=THREAD_JOIN_SECONDS)


def test_a_path_where_nothing_listens_raises_no_runtime_naming_docker_host_and_the_path(folder):
    nothing = folder / "none.sock"
    with pytest.raises(NoRuntime) as raised:
        Engine(nothing, docker_host_set=True).request("GET", "/_ping")
    assert "DOCKER_HOST" in str(raised.value)
    assert str(nothing) in str(raised.value)


def test_a_socket_that_refuses_the_connection_raises_no_runtime(folder):
    bound = folder / "bound.sock"
    with socket.socket(socket.AF_UNIX) as unused:
        unused.bind(str(bound))
        with pytest.raises(NoRuntime) as raised:
            Engine(bound, docker_host_set=False).request("GET", "/_ping")
    assert str(bound) in str(raised.value)


def test_a_socket_that_accepts_and_never_replies_raises_no_runtime_after_the_bound(folder):
    silent = folder / "silent.sock"
    with socket.socket(socket.AF_UNIX) as listener:
        listener.bind(str(silent))
        listener.listen()
        engine = Engine(silent, docker_host_set=False, answer_within=SHORT_BOUND_SECONDS)
        started = time.monotonic()
        with pytest.raises(NoRuntime):
            engine.request("GET", "/_ping")
        waited = time.monotonic() - started
    assert waited >= SHORT_BOUND_SECONDS * 0.9


def test_a_socket_path_over_the_platform_cap_raises_no_runtime(folder):
    too_long = folder / ("a" * 200 + ".sock")
    with pytest.raises(NoRuntime) as raised:
        Engine(too_long, docker_host_set=True).request("GET", "/_ping")
    assert str(too_long) in str(raised.value)


def test_the_engine_waits_thirty_seconds_by_default(folder):
    assert Engine(folder / "s.sock", docker_host_set=False).answer_within == 30


def test_a_request_returns_the_status_the_body_and_the_json_sent(serving):
    path, seen = serving(lambda _path, _received: (201, b'{"Id": "abc"}'))
    answer = Engine(path, docker_host_set=False).request(
        "POST", "/containers/create", {"Image": "sha256:1"}
    )
    assert answer == Answer(201, b'{"Id": "abc"}')
    assert answer.json() == {"Id": "abc"}
    assert [(method, target) for method, target, _ in seen] == [("POST", "/containers/create")]
    assert json.loads(seen[0][2]) == {"Image": "sha256:1"}


def test_a_request_with_no_payload_sends_no_body(serving):
    path, seen = serving(lambda _path, _received: (200, b"[]"))
    Engine(path, docker_host_set=False).request("GET", "/images/json")
    assert seen == [("GET", "/images/json", b"")]


def test_ping_passes_on_ok_and_raises_on_anything_else(serving):
    ok_path, _ = serving(lambda _path, _received: (200, b"OK"), "ok.sock")
    other_path, _ = serving(lambda _path, _received: (200, b"not ok"), "other.sock")
    Engine(ok_path, docker_host_set=False).ping()
    with pytest.raises(NoRuntime):
        Engine(other_path, docker_host_set=False).ping()

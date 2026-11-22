"""The runtime socket and the one adapter that speaks to the container runtime over it.

Serves SRS NFR-11 and acceptance criterion AC-2. NFDR QC-74 keeps the harness behind its own
seams, and QC-88 has the run reach one container runtime, through one socket: the path `DOCKER_HOST`
names, or the default one. `socket_path` reads the value the way the image build command reads it,
line for line: empty gives the default, a `unix://` url with an absolute path gives that path, an
absolute path gives itself, and every other value is refused.

The adapter sends HTTP/1.1 from the standard library over an `AF_UNIX` socket, one request for each
connection, and uses no client program and adds no dependency. Every way the socket gives no answer
raises one failure, naming `DOCKER_HOST` and the path tried.
"""

from __future__ import annotations

import http.client
import json
import socket
from dataclasses import dataclass
from pathlib import Path
from typing import Any

from tests.e2e.failures import NoRuntime, UnreadableDockerHost

DEFAULT_SOCKET = Path("/var/run/docker.sock")
UNIX_PREFIX = "unix://"
ENGINE_HOST_NAME = "engine"
ANSWER_WITHIN_SECONDS = 30.0
PING_PATH = "/_ping"
PING_ANSWER = b"OK"
JSON_HEADERS = {"Content-Type": "application/json"}


def socket_path(docker_host: str | None) -> Path:
    """The socket path `DOCKER_HOST` names, or the default one; refuse any other value."""
    if not docker_host:
        return DEFAULT_SOCKET
    if docker_host.startswith(f"{UNIX_PREFIX}/"):
        return Path(docker_host[len(UNIX_PREFIX) :])
    if docker_host.startswith("/"):
        return Path(docker_host)
    raise UnreadableDockerHost(docker_host)


@dataclass(frozen=True)
class Answer:
    """What the runtime answered: its status and its body."""

    status: int
    body: bytes

    def json(self) -> Any:
        return json.loads(self.body)


class _UnixConnection(http.client.HTTPConnection):
    """An HTTP connection that reaches its server through an `AF_UNIX` socket path."""

    def __init__(self, path: Path, answer_within: float) -> None:
        super().__init__(ENGINE_HOST_NAME, timeout=answer_within)
        self._path = path
        self._answer_within = answer_within

    def connect(self) -> None:
        opened = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        try:
            opened.settimeout(self._answer_within)
            opened.connect(str(self._path))
        except BaseException:
            opened.close()
            raise
        self.sock = opened


class Engine:
    """The container runtime at one socket: the port the harness uses, and its adapter."""

    def __init__(
        self,
        socket: Path,
        *,
        docker_host_set: bool,
        answer_within: float = ANSWER_WITHIN_SECONDS,
    ) -> None:
        self.socket = socket
        self.docker_host_set = docker_host_set
        self.answer_within = answer_within

    def request(self, method: str, path: str, payload: object | None = None) -> Answer:
        """One request over a connection of its own; `payload`, when given, goes as JSON."""
        connection = _UnixConnection(self.socket, self.answer_within)
        body = None if payload is None else json.dumps(payload).encode("utf-8")
        headers = {} if body is None else JSON_HEADERS
        try:
            connection.request(method, path, body=body, headers=headers)
            response = connection.getresponse()
            return Answer(response.status, response.read())
        except OSError as error:
            raise NoRuntime(str(self.socket), self.docker_host_set) from error
        finally:
            connection.close()

    def ping(self) -> None:
        """Pass when the runtime answers `OK` to its ping; raise `NoRuntime` otherwise."""
        if self.request("GET", PING_PATH).body != PING_ANSWER:
            raise NoRuntime(str(self.socket), self.docker_host_set)

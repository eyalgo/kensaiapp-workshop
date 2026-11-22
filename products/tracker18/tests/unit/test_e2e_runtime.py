"""Unit tests of how the end-to-end run reads the socket path from `DOCKER_HOST` (layer 1).

Checks SRS NFR-11 (the end-to-end run drives each of the three browsers) and acceptance criterion
AC-2 (the suite's end-to-end layer). NFDR QC-74 (the harness is replaceable behind its own seams)
and QC-88 (the run reaches one container runtime, through one socket) are the rules: every value
gives the socket path, or the refusal, that the image build command gives it, so one setting reads
one way in both commands.
"""

from __future__ import annotations

from pathlib import Path

import pytest
from tests.e2e.runtime import DEFAULT_SOCKET, socket_path

from tests.e2e.failures import UnreadableDockerHost

PODMAN_SOCKET = "/run/user/1000/podman/podman.sock"


def test_the_default_socket_is_the_one_docker_names():
    assert DEFAULT_SOCKET == Path("/var/run/docker.sock")


@pytest.mark.parametrize("unset_or_empty", [None, ""])
def test_an_unset_or_empty_value_reads_the_default_socket(unset_or_empty):
    assert socket_path(unset_or_empty) == Path("/var/run/docker.sock")


def test_a_unix_url_with_an_absolute_path_reads_that_path():
    assert socket_path(f"unix://{PODMAN_SOCKET}") == Path(PODMAN_SOCKET)


def test_an_absolute_path_reads_itself():
    assert socket_path(PODMAN_SOCKET) == Path(PODMAN_SOCKET)


@pytest.mark.parametrize(
    "value",
    ["tcp://127.0.0.1:2375", "unix://relative.sock", "relative.sock", "unix://"],
)
def test_every_other_value_is_refused_naming_the_value(value):
    with pytest.raises(UnreadableDockerHost) as refused:
        socket_path(value)
    assert refused.value.value == value
    assert value in str(refused.value)

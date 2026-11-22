"""Layer-6 walk that holds the end-to-end harness to one container runtime socket.

Checks SRS NFR-11 (the end-to-end run drives each of the three browsers) and acceptance criterion
AC-2 (the suite's end-to-end layer). NFDR QC-88 is the rule: the run reaches the container runtime
through the socket `DOCKER_HOST` names or the default one, and never through the home folder or a
runtime client's own settings. So no module under `tests/e2e/` names a socket path other than the
default, writes a `unix://` address with anything after it, names a runtime client's context,
configuration or settings file, or starts `podman`; and a separate check keeps it from starting
`docker`. The walk reads every module as a syntax tree through the shared reader, and each case
plants a copy under a temporary directory to show the walk can fail.
"""

from __future__ import annotations

import ast
from collections.abc import Callable
from pathlib import Path

import pytest

from tests.conftest import Module

DEFAULT_SOCKET = "/var/run/docker.sock"
SOCKET_SUFFIX = ".sock"
UNIX_PREFIX = "unix://"
CLIENT_SETTINGS_NAMES = ("DOCKER_CONTEXT", "DOCKER_CONFIG", "CONTAINER_HOST")
CLIENT_FILE_NAMES = (".docker", "config.json", "containers.conf")
PODMAN = "podman"
DOCKER = "docker"


# <walk>
def _strings(tree: ast.Module) -> list[tuple[int, str]]:
    return [
        (node.lineno, node.value)
        for node in ast.walk(tree)
        if isinstance(node, ast.Constant) and isinstance(node.value, str)
    ]


def _names(tree: ast.Module) -> list[tuple[int, str]]:
    names: list[tuple[int, str]] = []
    for node in ast.walk(tree):
        if isinstance(node, ast.Name):
            names.append((node.lineno, node.id))
        elif isinstance(node, ast.Attribute):
            names.append((node.lineno, node.attr))
    return names


def _first_word(text: str) -> str:
    words = text.split(None, 1)
    return words[0] if words else ""


def _string_findings(text: str) -> list[str]:
    found: list[str] = []
    if text.endswith(SOCKET_SUFFIX) and text != DEFAULT_SOCKET:
        found.append(f"names the socket {text!r}, which is not the default {DEFAULT_SOCKET}")
    if text.startswith(UNIX_PREFIX) and text != UNIX_PREFIX:
        found.append(f"writes the address {text!r}")
    if text in CLIENT_SETTINGS_NAMES:
        found.append(f"names the setting {text}")
    if any(piece in CLIENT_FILE_NAMES for piece in text.split("/")):
        found.append(f"names a runtime client's file in {text!r}")
    if _first_word(text) == PODMAN:
        found.append("starts podman")
    return found


def _assembled_unix_addresses(tree: ast.Module) -> list[int]:
    """The line of each f-string that begins `unix://` and fills in what follows it."""
    return [
        node.lineno
        for node in ast.walk(tree)
        if isinstance(node, ast.JoinedStr)
        and len(node.values) > 1
        and isinstance(node.values[0], ast.Constant)
        and node.values[0].value == UNIX_PREFIX
    ]


def findings(modules: list[Module]) -> list[str]:
    """One finding for each way a module under `tests/e2e/` leaves the one socket."""
    found: list[str] = []
    for module in modules:
        place = module.path.as_posix()
        for line, text in _strings(module.tree):
            found += [f"{place}:{line}: {why}" for why in _string_findings(text)]
        found += [
            f"{place}:{line}: writes a {UNIX_PREFIX} address with its path filled in"
            for line in _assembled_unix_addresses(module.tree)
        ]
        found += [
            f"{place}:{line}: names {name}"
            for line, name in _names(module.tree)
            if name in CLIENT_SETTINGS_NAMES
        ]
    return found


def docker_start_findings(modules: list[Module]) -> list[str]:
    """One finding for each string whose first word is `docker`: a start of the docker client."""
    return [
        f"{module.path.as_posix()}:{line}: starts docker"
        for module in modules
        for line, text in _strings(module.tree)
        if _first_word(text) == DOCKER
    ]


# </walk>


def planted(end_to_end_walk_of: Callable, root: Path, source: str) -> list[str]:
    target = root / "tests" / "e2e" / "planted.py"
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text(source, encoding="utf-8")
    return findings(end_to_end_walk_of(root).modules())


def test_the_harness_as_it_stands_passes(end_to_end_walk_of: Callable) -> None:
    assert findings(end_to_end_walk_of().modules()) == []


PLANTED_FORMS = [
    pytest.param('SOCKET = "/tmp/other.sock"\n', id="another-socket"),
    pytest.param('SOCKET = "unix:///tmp/x.sock"\n', id="unix-address"),
    pytest.param('ADDRESS = "unix:///var/run/docker.sock"\n', id="unix-address-of-the-default"),
    pytest.param('path = "/x"\nADDRESS = f"unix://{path}"\n', id="unix-address-as-an-f-string"),
    pytest.param('import os\nos.environ.get("DOCKER_CONTEXT")\n', id="docker-context"),
    pytest.param('import os\nos.environ.get("DOCKER_CONFIG")\n', id="docker-config"),
    pytest.param('import os\nos.environ.get("CONTAINER_HOST")\n', id="container-host"),
    pytest.param("DOCKER_CONTEXT = 1\n", id="a-name-docker-context"),
    pytest.param('FOLDER = ".docker"\n', id="the-docker-folder"),
    pytest.param('FILE = "config.json"\n', id="the-config-file"),
    pytest.param('FILE = "containers.conf"\n', id="the-containers-file"),
    pytest.param('FILE = "/somewhere/.docker/config.json"\n', id="a-path-through-the-folder"),
    pytest.param('COMMAND = ["podman", "ps"]\n', id="a-start-of-podman"),
    pytest.param('COMMAND = "podman ps"\n', id="a-command-line-of-podman"),
]


@pytest.mark.parametrize("source", PLANTED_FORMS)
def test_each_of_these_planted_forms_fails(
    end_to_end_walk_of: Callable, tmp_path: Path, source: str
) -> None:
    assert planted(end_to_end_walk_of, tmp_path, source)


def test_a_planted_default_socket_passes(end_to_end_walk_of: Callable, tmp_path: Path) -> None:
    source = 'DEFAULT = "/var/run/docker.sock"\nPREFIX = "unix://"\nNAME = "DOCKER_HOST"\n'
    assert planted(end_to_end_walk_of, tmp_path, source) == []


def test_a_message_that_only_names_the_form_passes(
    end_to_end_walk_of: Callable, tmp_path: Path
) -> None:
    source = 'MESSAGE = "Set it with or without unix:// before it."\n'
    assert planted(end_to_end_walk_of, tmp_path, source) == []


def test_the_harness_starts_no_docker_client(end_to_end_walk_of: Callable) -> None:
    assert docker_start_findings(end_to_end_walk_of().modules()) == []


def test_a_planted_start_of_docker_fails_in_its_own_test_function(
    end_to_end_walk_of: Callable, tmp_path: Path
) -> None:
    source = 'COMMAND = ["docker", "ps"]\n'
    assert planted(end_to_end_walk_of, tmp_path, source) == []
    assert docker_start_findings(end_to_end_walk_of(tmp_path).modules())


def test_a_folder_with_no_module_fails(end_to_end_walk_of: Callable, tmp_path: Path) -> None:
    (tmp_path / "tests" / "e2e").mkdir(parents=True)
    with pytest.raises(AssertionError):
        findings(end_to_end_walk_of(tmp_path).modules())

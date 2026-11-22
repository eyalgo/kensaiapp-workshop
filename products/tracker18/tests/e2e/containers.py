"""The browser container: finding its image, and starting and removing the container.

Serves SRS NFR-11 and acceptance criterion AC-2. NFDR QC-74 keeps the harness behind its own
seams, QC-76 has a leg fail where it would otherwise build or pull an image, and QC-86 has the
browser open the tracker at its own loopback address. ADR-0008 records the choice of images.

The image's name is the one value on the one marker line of its build definition, and this module
holds the one marker under `tests/e2e/`. The image is found by listing the runtime's images once
and matching each image's tags exactly against the three forms a runtime lists a name under, never
by asking the runtime to resolve a name, because a name lookup may be resolved through a registry
search. The container is made from the image's ID, so the runtime has nothing to pull. When no
image matches, the leg fails with `ImageNotBuilt`: that raise is where it fails instead of
fetching.

The driver's port is published on the loopback only, at the number the driver listens on, because a
driver checks the port of each request's Host header against its own and answers no other. The
container is removed, by force, the moment the create has answered and however the block ends.
"""

from __future__ import annotations

import json
from collections.abc import Iterator
from contextlib import contextmanager
from dataclasses import dataclass

from tests.e2e.failures import (
    BrowserDidNotStart,
    ImageNotBuilt,
    NoImageName,
    runtime_status_reason,
)
from tests.e2e.runtime import Answer, Engine

IMAGE_NAME_MARKER = "# tracker18-image:"
THIS_BROWSER = "This browser"
LOOPBACK = "127.0.0.1"
SHARED_MEMORY_BYTES = 512 * 1024 * 1024
IMAGES_PATH = "/images/json"
CREATE_PATH = "/containers/create"
SUCCESS_STATUSES = range(200, 300)


@dataclass(frozen=True)
class Container:
    """A running browser container: its ID and the address its driver is published at."""

    id: str
    driver_address: tuple[str, int]


def image_name(definition_text: str, definition: str) -> str:
    """The name on the one marker line of the definition; `NoImageName` for none or for several."""
    names = [
        line[len(IMAGE_NAME_MARKER) :].strip()
        for line in definition_text.splitlines()
        if line.startswith(IMAGE_NAME_MARKER)
    ]
    if len(names) > 1:
        raise NoImageName(definition, len(names), IMAGE_NAME_MARKER)
    if not names or not names[0]:
        raise NoImageName(definition, 0, IMAGE_NAME_MARKER)
    return names[0]


def listed_forms(name: str) -> list[str]:
    """The three forms a runtime lists an image's name under, in the order they are tried."""
    return [name, f"localhost/{name}", f"docker.io/library/{name}"]


def _runtime_message(answer: Answer) -> str:
    try:
        document = answer.json()
    except ValueError:
        document = None
    if isinstance(document, dict) and isinstance(document.get("message"), str):
        return document["message"]
    return answer.body.decode("utf-8", errors="replace").strip()


def _checked(answer: Answer, browser: str) -> Answer:
    if answer.status not in SUCCESS_STATUSES:
        reason = runtime_status_reason(answer.status, _runtime_message(answer))
        raise BrowserDidNotStart(browser, reason)
    return answer


def find_image(engine: Engine, name: str, *, browser: str = THIS_BROWSER) -> str:
    """The ID of the first image whose tags hold one of the three forms of the name exactly.

    Raises `ImageNotBuilt` when none does. The runtime is asked once, for its list, and nothing
    is built or pulled.
    """
    wanted = listed_forms(name)
    for image in _checked(engine.request("GET", IMAGES_PATH), browser).json():
        if any(tag in wanted for tag in image.get("RepoTags") or []):
            return str(image["Id"])
    raise ImageNotBuilt(name)


def _create_request(image_id: str, command: list[str], driver_port: int) -> dict[str, object]:
    port = f"{driver_port}/tcp"
    return {
        "Image": image_id,
        "Cmd": command,
        "ExposedPorts": {port: {}},
        "HostConfig": {
            "PortBindings": {port: [{"HostIp": LOOPBACK, "HostPort": str(driver_port)}]},
            "ShmSize": SHARED_MEMORY_BYTES,
        },
    }


def _published_port(engine: Engine, container_id: str, driver_port: int, browser: str) -> int:
    answer = _checked(engine.request("GET", f"/containers/{container_id}/json"), browser)
    ports = json.loads(answer.body).get("NetworkSettings", {}).get("Ports") or {}
    bindings = ports.get(f"{driver_port}/tcp") or []
    if not bindings:
        raise BrowserDidNotStart(browser, answer.body.decode("utf-8", errors="replace"))
    return int(bindings[0]["HostPort"])


@contextmanager
def browser_container(
    engine: Engine,
    *,
    image_id: str,
    command: list[str],
    driver_port: int,
    browser: str = THIS_BROWSER,
) -> Iterator[Container]:
    """Create the container from the image ID, start it, and yield it with its driver address.

    The container is removed with force when anything fails after the create, and when the block
    ends however it ends. A runtime answer outside success raises `BrowserDidNotStart`, carrying
    the status and the runtime's own message.
    """
    created = _checked(
        engine.request("POST", CREATE_PATH, _create_request(image_id, command, driver_port)),
        browser,
    )
    container_id = str(json.loads(created.body)["Id"])
    try:
        _checked(engine.request("POST", f"/containers/{container_id}/start"), browser)
        port = _published_port(engine, container_id, driver_port, browser)
        yield Container(container_id, (LOOPBACK, port))
    finally:
        engine.request("DELETE", f"/containers/{container_id}?force=true")

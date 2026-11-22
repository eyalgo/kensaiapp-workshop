"""Unit tests of the module that starts a browser container (layer 1), with a checked mock of the
runtime's adapter handed in.

Checks SRS NFR-11 (the end-to-end run drives each of the three browsers) and acceptance criterion
AC-2 (the suite's end-to-end layer). NFDR QC-74 (the harness is replaceable behind its own seams),
QC-76 (a leg never builds or pulls an image) and QC-86 (a browser opens the tracker at its own
loopback address) are the rules: the image is found by an exact match over three listed forms and
the container is made from the image's ID, so the runtime cannot pull; the driver's port is
published on the loopback only; and the container is removed, by force, however the block ends.
"""

from __future__ import annotations

import json
from collections.abc import Callable
from unittest.mock import create_autospec

import pytest

from tests.e2e.containers import (
    IMAGE_NAME_MARKER,
    browser_container,
    find_image,
    image_name,
    listed_forms,
)
from tests.e2e.failures import BrowserDidNotStart, ImageNotBuilt, NoImageName
from tests.e2e.runtime import Answer, Engine

IMAGE = "tracker18-chrome:e2e"
IMAGE_ID = "sha256:0a1b2c"
CONTAINER_ID = "c0ffee"
DRIVER_PORT = 9515
PUBLISHED_PORT = 49321
DEFINITION = "images/chrome/Dockerfile"
COMMAND = ["chromedriver", f"--port={DRIVER_PORT}"]
DEFINITION_TEXT = f"{IMAGE_NAME_MARKER} {IMAGE}\n#\n# WHY\nFROM debian\n"


def json_answer(status: int, document: object) -> Answer:
    return Answer(status, json.dumps(document).encode("utf-8"))


def listing(*tag_lists: list[str] | None) -> Answer:
    return json_answer(
        200,
        [{"Id": f"{IMAGE_ID}{index}", "RepoTags": tags} for index, tags in enumerate(tag_lists)],
    )


def inspected(port: int | None = PUBLISHED_PORT) -> Answer:
    ports = {f"{DRIVER_PORT}/tcp": [{"HostIp": "127.0.0.1", "HostPort": str(port)}]}
    return json_answer(200, {"NetworkSettings": {"Ports": ports if port else {}}})


def engine_answering(
    listed: Answer | None = None,
    create: Answer | None = None,
    start: Answer | None = None,
    inspect: Answer | None = None,
):
    """A checked mock of `Engine` that answers each runtime call from the arguments given."""
    engine = create_autospec(Engine, spec_set=True, instance=True)
    answers: dict[tuple[str, str], Answer] = {
        ("GET", "/images/json"): listed or listing([IMAGE]),
        ("POST", "/containers/create"): create or json_answer(201, {"Id": CONTAINER_ID}),
        ("POST", f"/containers/{CONTAINER_ID}/start"): start or Answer(204, b""),
        ("GET", f"/containers/{CONTAINER_ID}/json"): inspect or inspected(),
        ("DELETE", f"/containers/{CONTAINER_ID}?force=true"): Answer(204, b""),
    }

    def request(method: str, path: str, payload: object | None = None) -> Answer:
        return answers[(method, path)]

    engine.request.side_effect = request
    return engine


def calls_of(engine) -> list[tuple[str, str]]:
    return [(call.args[0], call.args[1]) for call in engine.request.call_args_list]


def payload_of(engine, path: str) -> dict:
    (call,) = [call for call in engine.request.call_args_list if call.args[1] == path]
    return call.args[2]


def run_container(engine, body: Callable[[object], None] = lambda container: None):
    with browser_container(
        engine, image_id=IMAGE_ID, command=COMMAND, driver_port=DRIVER_PORT
    ) as container:
        body(container)


def test_the_image_name_is_read_from_the_one_marker_line_and_follows_a_changed_line():
    assert image_name(DEFINITION_TEXT, DEFINITION) == IMAGE
    changed = DEFINITION_TEXT.replace(IMAGE, "tracker18-chrome:next")
    assert image_name(changed, DEFINITION) == "tracker18-chrome:next"


@pytest.mark.parametrize(
    ("text", "count"),
    [
        pytest.param("FROM debian\n", 0, id="none"),
        pytest.param(f"{IMAGE_NAME_MARKER} a:1\n{IMAGE_NAME_MARKER} b:2\n", 2, id="two"),
        pytest.param(f"{IMAGE_NAME_MARKER}\nFROM debian\n", 0, id="a-marker-with-no-name"),
    ],
)
def test_zero_marker_lines_or_two_raise_no_image_name(text, count):
    with pytest.raises(NoImageName) as raised:
        image_name(text, DEFINITION)
    assert raised.value.definition == DEFINITION
    assert raised.value.count == count


def test_the_listed_forms_are_the_bare_name_localhost_and_docker_io_library_in_that_order():
    assert listed_forms(IMAGE) == [
        IMAGE,
        f"localhost/{IMAGE}",
        f"docker.io/library/{IMAGE}",
    ]


@pytest.mark.parametrize("form", listed_forms(IMAGE))
def test_an_image_listed_under_each_of_the_three_forms_is_found(form):
    engine = engine_answering(listed=listing(["other:1"], [form]))
    assert find_image(engine, IMAGE) == f"{IMAGE_ID}1"


def test_an_image_listed_only_under_another_registry_raises_image_not_built():
    engine = engine_answering(listed=listing([f"registry.example/{IMAGE}"]))
    with pytest.raises(ImageNotBuilt) as raised:
        find_image(engine, IMAGE)
    assert IMAGE in str(raised.value)
    assert "images/build.sh" in str(raised.value)


def test_an_image_with_no_tags_is_passed_over():
    engine = engine_answering(listed=listing(None, [IMAGE]))
    assert find_image(engine, IMAGE) == f"{IMAGE_ID}1"


def test_no_request_names_the_pull_or_build_path():
    engine = engine_answering()
    find_image(engine, IMAGE)
    run_container(engine)
    for _method, path in calls_of(engine):
        assert "/images/create" not in path
        assert "/build" not in path


def test_the_container_is_created_from_the_image_id_not_the_name():
    engine = engine_answering()
    run_container(engine)
    created = payload_of(engine, "/containers/create")
    assert created["Image"] == IMAGE_ID
    assert created["Cmd"] == COMMAND
    assert f"{DRIVER_PORT}/tcp" in created["ExposedPorts"]


def test_the_create_request_publishes_the_driver_port_on_loopback_only():
    engine = engine_answering()
    seen = []
    run_container(engine, seen.append)
    bindings = payload_of(engine, "/containers/create")["HostConfig"]["PortBindings"]
    assert bindings == {
        f"{DRIVER_PORT}/tcp": [{"HostIp": "127.0.0.1", "HostPort": str(DRIVER_PORT)}]
    }
    (container,) = seen
    assert container.id == CONTAINER_ID
    assert container.driver_address == ("127.0.0.1", PUBLISHED_PORT)


def test_the_create_request_gives_the_browser_shared_memory_above_the_default():
    engine = engine_answering()
    run_container(engine)
    shared_memory = payload_of(engine, "/containers/create")["HostConfig"]["ShmSize"]
    assert shared_memory >= 256 * 1024 * 1024


FORCE_DELETE = ("DELETE", f"/containers/{CONTAINER_ID}?force=true")


def test_the_container_is_removed_with_force_when_the_block_raises():
    engine = engine_answering()

    def fail(_container):
        raise RuntimeError("the test failed")

    with pytest.raises(RuntimeError):
        run_container(engine, fail)
    assert calls_of(engine).count(FORCE_DELETE) == 1


def test_the_container_is_removed_when_the_start_fails_after_the_create():
    engine = engine_answering(start=json_answer(500, {"message": "no such device"}))
    with pytest.raises(BrowserDidNotStart):
        run_container(engine)
    assert FORCE_DELETE in calls_of(engine)


def test_the_container_is_removed_when_the_block_ends_normally():
    engine = engine_answering()
    run_container(engine)
    assert calls_of(engine)[-1] == FORCE_DELETE


def test_a_non_2xx_create_raises_browser_did_not_start_carrying_the_runtimes_message():
    engine = engine_answering(create=json_answer(409, {"message": "name already in use"}))
    with pytest.raises(BrowserDidNotStart) as raised:
        run_container(engine)
    assert "409" in str(raised.value)
    assert "name already in use" in str(raised.value)
    assert FORCE_DELETE not in calls_of(engine)


def test_a_published_port_the_runtime_does_not_report_raises_browser_did_not_start():
    engine = engine_answering(inspect=inspected(None))
    with pytest.raises(BrowserDidNotStart):
        run_container(engine)
    assert FORCE_DELETE in calls_of(engine)


def test_a_listing_the_runtime_refuses_raises_browser_did_not_start():
    engine = engine_answering(listed=json_answer(500, {"message": "store is locked"}))
    with pytest.raises(BrowserDidNotStart) as raised:
        find_image(engine, IMAGE)
    assert "store is locked" in str(raised.value)

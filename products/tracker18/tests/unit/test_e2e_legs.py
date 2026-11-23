"""Unit tests of the legs (layer 1): which browsers a run drives, and the order each leg starts in,
with checked mocks of the runtime, the drivers and the way across handed in.

Checks SRS NFR-11 (the end-to-end run drives each of the three browsers) and acceptance criterion
AC-2 (the suite's end-to-end layer). NFDR QC-74 (the harness is replaceable behind its own seams),
QC-76 (a leg fails where it would otherwise build or pull an image), QC-82 (a leg is never skipped
for what the machine lacks) and QC-88 (the run reaches one container runtime through one socket)
are the rules: an unreadable socket setting fails before any request, every unexpected error
reaches the caller unchanged, a release is recorded once the browser has started, and the session,
the container and the way across close however the body ends.
"""

from __future__ import annotations

import json
from collections.abc import Iterator
from contextlib import contextmanager, nullcontext
from pathlib import Path
from unittest.mock import create_autospec

import pytest

from tests.e2e.containers import IMAGE_NAME_MARKER
from tests.e2e.drivers import Drivers, Session
from tests.e2e.failures import (
    BrowserDidNotStart,
    ImageNotBuilt,
    NoRuntime,
    UnreadableDockerHost,
    WebKitNotInstalled,
)
from tests.e2e.legs import (
    CHROME,
    FIREFOX,
    LEGS,
    WEBKIT,
    drive_in_container,
    drive_webkit,
)
from tests.e2e.pages import PageReport
from tests.e2e.releases import ReleaseLines
from tests.e2e.runtime import Answer, Engine
from tests.e2e.way_across import way_across
from tests.e2e.webkit import WebKit

IMAGE = "tracker18-chrome:e2e"
IMAGE_ID = "sha256:0a1b2c"
CONTAINER_ID = "c0ffee"
PUBLISHED_PORT = 49321
PROXY_PORT = 43210
TRACKER_PORT = 38080
RELEASE = "131.0.6778.85"
DEFINITION_TEXT = f"{IMAGE_NAME_MARKER} {IMAGE}\nFROM debian\n"
DOCKER_HOST = "/tmp/runtime.sock"


def json_answer(status: int, document: object) -> Answer:
    return Answer(status, json.dumps(document).encode("utf-8"))


def engine_with(images: list[dict[str, object]] | None = None) -> Engine:
    """A checked mock of `Engine` that holds the image listed and answers a container's life."""
    engine = create_autospec(Engine, spec_set=True, instance=True)
    ports = {
        f"{CHROME.driver_port}/tcp": [{"HostIp": "127.0.0.1", "HostPort": str(PUBLISHED_PORT)}]
    }
    listed = images if images is not None else [{"Id": IMAGE_ID, "RepoTags": [IMAGE]}]
    answers = {
        ("GET", "/images/json"): json_answer(200, listed),
        ("POST", "/containers/create"): json_answer(201, {"Id": CONTAINER_ID}),
        ("POST", f"/containers/{CONTAINER_ID}/start"): Answer(204, b""),
        ("GET", f"/containers/{CONTAINER_ID}/json"): json_answer(
            200, {"NetworkSettings": {"Ports": ports}}
        ),
        ("DELETE", f"/containers/{CONTAINER_ID}?force=true"): Answer(204, b""),
    }
    engine.request.side_effect = lambda method, path, payload=None: answers[(method, path)]
    return engine


def drivers_starting(session: Session) -> Drivers:
    drivers = create_autospec(Drivers, spec_set=True, instance=True)
    drivers.remote.return_value = session
    return drivers


def session_of(release: str = RELEASE) -> Session:
    session = create_autospec(Session, spec_set=True, instance=True)
    session.release.return_value = release
    return session


def way_across_giving(port: int = PROXY_PORT):
    opened = create_autospec(way_across)
    opened.side_effect = lambda tracker_port: nullcontext(port)
    return opened


def deleted(engine: Engine) -> bool:
    return any(
        call.args[0] == "DELETE" and call.args[1] == f"/containers/{CONTAINER_ID}?force=true"
        for call in engine.request.call_args_list
    )


def driven(
    *,
    engine: Engine | None = None,
    drivers: Drivers | None = None,
    releases: ReleaseLines | None = None,
    opened=None,
    docker_host: str | None = DOCKER_HOST,
    open_engine=None,
):
    engine = engine or engine_with()
    return drive_in_container(
        CHROME,
        docker_host=docker_host,
        open_engine=open_engine or (lambda socket: engine),
        definition_text=DEFINITION_TEXT,
        way_across=opened or way_across_giving(),
        drivers=drivers or drivers_starting(session_of()),
        releases=releases or create_autospec(ReleaseLines, spec_set=True, instance=True),
        tracker_port=TRACKER_PORT,
    )


def test_the_legs_are_chrome_firefox_and_webkit_with_ids_naming_each() -> None:
    assert LEGS == [CHROME, FIREFOX, WEBKIT]
    assert [leg.test_id for leg in LEGS] == ["chrome", "firefox", "webkit"]


def test_each_container_leg_names_its_definition_and_driver_command() -> None:
    assert CHROME.definition == "images/chrome/Dockerfile"
    assert FIREFOX.definition == "images/firefox/Dockerfile"
    assert CHROME.command[0] == "chromedriver"
    assert FIREFOX.command[0] == "geckodriver"
    for leg in (CHROME, FIREFOX):
        assert str(leg.driver_port) in " ".join(leg.command)


def test_a_tcp_docker_host_raises_unreadable_before_the_engine_is_opened() -> None:
    open_engine = create_autospec(lambda socket: None)
    drivers = create_autospec(Drivers, spec_set=True, instance=True)
    unreadable = driven(
        docker_host="tcp://127.0.0.1:2375", open_engine=open_engine, drivers=drivers
    )
    with pytest.raises(UnreadableDockerHost), unreadable:
        pass
    open_engine.assert_not_called()
    drivers.remote.assert_not_called()


def test_the_engine_is_opened_at_the_socket_the_setting_names() -> None:
    open_engine = create_autospec(lambda socket: None)
    open_engine.return_value = engine_with()
    with driven(open_engine=open_engine):
        pass
    open_engine.assert_called_once_with(Path(DOCKER_HOST))


def test_no_runtime_from_ping_propagates_unchanged() -> None:
    engine = engine_with()
    engine.ping.side_effect = NoRuntime(DOCKER_HOST, True)
    with pytest.raises(NoRuntime) as raised, driven(engine=engine):
        pass
    assert raised.value is engine.ping.side_effect


def test_a_listing_without_the_image_raises_image_not_built_and_remote_is_never_called() -> None:
    engine = engine_with(images=[{"Id": "x", "RepoTags": ["registry.example/" + IMAGE]}])
    drivers = drivers_starting(session_of())
    with pytest.raises(ImageNotBuilt), driven(engine=engine, drivers=drivers):
        pass
    drivers.remote.assert_not_called()


def test_a_browser_that_does_not_start_propagates_and_the_container_is_removed() -> None:
    engine = engine_with()
    drivers = create_autospec(Drivers, spec_set=True, instance=True)
    drivers.remote.side_effect = BrowserDidNotStart("Chrome", "driver gone")
    with pytest.raises(BrowserDidNotStart), driven(engine=engine, drivers=drivers):
        pass
    assert deleted(engine)


def test_a_container_leg_hands_the_drivers_the_containers_driver_address_and_the_way_across_port():
    opened = way_across_giving()
    drivers = drivers_starting(session_of())
    with driven(drivers=drivers, opened=opened):
        pass
    opened.assert_called_once_with(TRACKER_PORT)
    drivers.remote.assert_called_once_with(
        browser="Chrome", driver_address=("127.0.0.1", PUBLISHED_PORT), proxy_port=PROXY_PORT
    )


def webkit_starting(session: Session) -> WebKit:
    webkit = create_autospec(WebKit, spec_set=True, instance=True)
    webkit.start.return_value = session
    return webkit


def test_webkit_starts_through_its_adapter_and_never_the_engine_or_remote() -> None:
    webkit = webkit_starting(session_of("27.2 (playwright 1.65.2)"))
    releases = create_autospec(ReleaseLines, spec_set=True, instance=True)
    with drive_webkit(webkit=webkit, releases=releases, tracker_port=TRACKER_PORT):
        pass
    webkit.start.assert_called_once_with()
    releases.record.assert_called_once_with("WebKit", "27.2 (playwright 1.65.2)")


def test_a_webkit_leg_whose_start_raises_not_installed_propagates_and_records_nothing() -> None:
    failure = WebKitNotInstalled(Path("/browsers"), True)
    webkit = create_autospec(WebKit, spec_set=True, instance=True)
    webkit.start.side_effect = failure
    releases = create_autospec(ReleaseLines, spec_set=True, instance=True)
    starting = drive_webkit(webkit=webkit, releases=releases, tracker_port=TRACKER_PORT)
    with pytest.raises(WebKitNotInstalled) as raised, starting:
        pass
    assert raised.value is failure
    releases.record.assert_not_called()


def test_a_failing_body_still_closes_the_webkit_session_once() -> None:
    session = session_of()
    releases = create_autospec(ReleaseLines, spec_set=True, instance=True)
    starting = drive_webkit(
        webkit=webkit_starting(session), releases=releases, tracker_port=TRACKER_PORT
    )
    with pytest.raises(RuntimeError, match="the body failed"), starting:
        raise RuntimeError("the body failed")
    session.close.assert_called_once_with()


def test_a_body_that_ends_normally_closes_the_webkit_session_once() -> None:
    session = session_of()
    releases = create_autospec(ReleaseLines, spec_set=True, instance=True)
    with drive_webkit(
        webkit=webkit_starting(session), releases=releases, tracker_port=TRACKER_PORT
    ):
        pass
    session.close.assert_called_once_with()


def test_the_webkit_leg_opens_the_trackers_loopback_address_through_its_session() -> None:
    session = session_of()
    releases = create_autospec(ReleaseLines, spec_set=True, instance=True)
    starting = drive_webkit(
        webkit=webkit_starting(session), releases=releases, tracker_port=TRACKER_PORT
    )
    with starting as browser:
        browser.open("/")
    session.open.assert_called_once_with(f"http://127.0.0.1:{TRACKER_PORT}/")


def test_the_release_is_recorded_once_before_the_yield_and_not_at_all_when_the_start_fails() -> (
    None
):
    releases = create_autospec(ReleaseLines, spec_set=True, instance=True)
    with driven(releases=releases):
        releases.record.assert_called_once_with("Chrome", RELEASE)
    releases.record.assert_called_once_with("Chrome", RELEASE)

    not_started = create_autospec(ReleaseLines, spec_set=True, instance=True)
    drivers = create_autospec(Drivers, spec_set=True, instance=True)
    drivers.remote.side_effect = BrowserDidNotStart("Chrome", "driver gone")
    with pytest.raises(BrowserDidNotStart), driven(drivers=drivers, releases=not_started):
        pass
    not_started.record.assert_not_called()


def test_a_failing_body_still_closes_the_session_and_removes_the_container() -> None:
    engine = engine_with()
    session = session_of()
    failing = driven(engine=engine, drivers=drivers_starting(session))
    with pytest.raises(RuntimeError, match="the body failed"), failing:
        raise RuntimeError("the body failed")
    session.close.assert_called_once_with()
    assert deleted(engine)


def test_a_container_leg_starts_in_its_steps_order_and_closes_in_the_reverse() -> None:
    steps: list[str] = []
    engine = engine_with()
    answering = engine.request.side_effect

    def request(method: str, path: str, payload: object | None = None) -> Answer:
        steps.append(f"{method} {path}")
        return answering(method, path, payload)

    engine.request.side_effect = request
    engine.ping.side_effect = lambda: steps.append("ping")

    @contextmanager
    def proxy(tracker_port: int) -> Iterator[int]:
        steps.append("way across opened")
        yield PROXY_PORT
        steps.append("way across closed")

    opened = create_autospec(way_across)
    opened.side_effect = proxy
    session = session_of()
    session.close.side_effect = lambda: steps.append("session closed")
    drivers = drivers_starting(session)
    drivers.remote.side_effect = lambda **options: steps.append("remote") or session
    releases = create_autospec(ReleaseLines, spec_set=True, instance=True)
    releases.record.side_effect = lambda browser, version: steps.append("release recorded")

    with driven(engine=engine, drivers=drivers, releases=releases, opened=opened):
        steps.append("body")
    assert steps == [
        "ping",
        "GET /images/json",
        "way across opened",
        "POST /containers/create",
        f"POST /containers/{CONTAINER_ID}/start",
        f"GET /containers/{CONTAINER_ID}/json",
        "remote",
        "release recorded",
        "body",
        "session closed",
        f"DELETE /containers/{CONTAINER_ID}?force=true",
        "way across closed",
    ]


def test_the_session_closes_when_the_body_ends_normally() -> None:
    session = session_of()
    with driven(drivers=drivers_starting(session)):
        session.close.assert_not_called()
    session.close.assert_called_once_with()


def test_opening_the_root_path_opens_the_trackers_loopback_address() -> None:
    session = session_of()
    with driven(drivers=drivers_starting(session)) as browser:
        browser.open("/")
    session.open.assert_called_once_with(f"http://127.0.0.1:{TRACKER_PORT}/")


def test_the_driven_browser_carries_the_release_the_session_reported() -> None:
    with driven(drivers=drivers_starting(session_of("7.7"))) as browser:
        assert browser.release == "7.7"


def test_page_opened_judges_the_report_against_the_address_opened() -> None:
    session = session_of()
    address = f"http://127.0.0.1:{TRACKER_PORT}/"
    session.report.return_value = PageReport(address, 200, True)
    with driven(drivers=drivers_starting(session)) as browser:
        browser.open("/")
        assert browser.page_opened() is True
        session.report.return_value = PageReport("chrome-error://chromewebdata/", 200, True)
        assert browser.page_opened() is False


def test_page_opened_is_false_before_anything_is_opened() -> None:
    session = session_of()
    session.report.return_value = PageReport(f"http://127.0.0.1:{TRACKER_PORT}/", 200, True)
    with driven(drivers=drivers_starting(session)) as browser:
        assert browser.page_opened() is False

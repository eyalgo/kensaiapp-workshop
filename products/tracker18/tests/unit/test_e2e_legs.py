"""Unit tests of the legs (layer 1): which browsers a run drives, and the order each leg starts in,
with checked mocks of the runtime, the drivers and the way across handed in.

Checks SRS NFR-11 (the end-to-end run drives each of the three browsers) and acceptance criterion
AC-2 (the suite's end-to-end layer). NFDR QC-74 (the harness is replaceable behind its own seams),
QC-76 (a leg fails where it would otherwise build or pull an image), QC-82 (a leg is never skipped
for what the machine lacks) and QC-88 (the run reaches one container runtime through one socket)
are the rules: an unreadable socket setting fails before any request, every unexpected error
reaches the caller unchanged, a release is recorded once the browser has started, and the session,
the container and the way across close however the body ends. Each leg starts through the start
press: a browser whose first press misses is launched again, in the same container, and the count
of launches is recorded with its release.
"""

from __future__ import annotations

import itertools
import json
from collections.abc import Callable, Iterator
from contextlib import contextmanager, nullcontext
from pathlib import Path
from unittest.mock import call, create_autospec

import pytest

from tests.e2e.containers import IMAGE_NAME_MARKER
from tests.e2e.drivers import Drivers, Session
from tests.e2e.failures import (
    BrowserDidNotStart,
    ImageNotBuilt,
    NoRuntime,
    NotATrackerAddress,
    NotOnPage,
    StartPressMissed,
    UnreadableDockerHost,
    WaitedPastBound,
    WebKitNotInstalled,
)
from tests.e2e.legs import (
    CHROME,
    FIREFOX,
    LEGS,
    WEBKIT,
    DrivenBrowser,
    drive_in_container,
    drive_webkit,
)
from tests.e2e.pages import BrowserSession, PageReport
from tests.e2e.releases import ReleaseLines
from tests.e2e.runtime import Answer, Engine
from tests.e2e.starting import LAUNCH_LIMIT
from tests.e2e.targets import css
from tests.e2e.tracker_ports import TrackerPorts
from tests.e2e.waiting import WAIT_BOUND_SECONDS, Clock
from tests.e2e.way_across import way_across
from tests.e2e.webkit import WebKit

IMAGE = "tracker18-chrome:e2e"
IMAGE_ID = "sha256:0a1b2c"
CONTAINER_ID = "c0ffee"
PUBLISHED_PORT = 49321
PROXY_PORT = 43210
TRACKER_PORT = 38080
SECOND_PORT = 38081
CLOSED_PORT = 38082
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
    session.start_press_reached.return_value = True
    return session


def registry_of(*open_ports: int) -> TrackerPorts:
    """The real registry, with a tracker open at each port given."""
    registry = TrackerPorts()
    for port in open_ports:
        registry.open(port)
    return registry


def clock_of() -> Clock:
    """A checked mock of `Clock` whose reading never passes the bound."""
    clock = create_autospec(Clock, spec_set=True, instance=True)
    clock.reading.return_value = 0.0
    return clock


def clock_past_the_bound() -> Clock:
    """A checked mock of `Clock` whose reading moves past the bound at its second answer."""
    clock = create_autospec(Clock, spec_set=True, instance=True)
    readings = itertools.count(0, WAIT_BOUND_SECONDS + 1)
    clock.reading.side_effect = lambda: float(next(readings))
    return clock


def way_across_giving(port: int = PROXY_PORT):
    opened = create_autospec(way_across)
    opened.side_effect = lambda ports: nullcontext(port)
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
    ports: TrackerPorts | None = None,
    clock: Clock | None = None,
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
        tracker_ports=ports or registry_of(TRACKER_PORT),
        clock=clock or clock_of(),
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
    drivers = drivers_starting(session_of())
    with pytest.raises(NoRuntime) as raised, driven(engine=engine, drivers=drivers):
        pass
    assert raised.value is engine.ping.side_effect
    drivers.remote.assert_not_called()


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
    opened.assert_called_once()
    drivers.remote.assert_called_once_with(
        browser="Chrome", driver_address=("127.0.0.1", PUBLISHED_PORT), proxy_port=PROXY_PORT
    )


def hands() -> dict[str, object]:
    """The port, the registry and the clock every `drive_webkit` call is handed."""
    return {
        "tracker_port": TRACKER_PORT,
        "tracker_ports": registry_of(TRACKER_PORT),
        "clock": clock_of(),
    }


def webkit_starting(session: Session) -> WebKit:
    webkit = create_autospec(WebKit, spec_set=True, instance=True)
    webkit.start.return_value = session
    return webkit


def test_webkit_starts_through_its_adapter_and_never_the_engine_or_remote() -> None:
    webkit = webkit_starting(session_of("27.2 (playwright 1.65.2)"))
    releases = create_autospec(ReleaseLines, spec_set=True, instance=True)
    with drive_webkit(webkit=webkit, releases=releases, **hands()):
        pass
    webkit.start.assert_called_once_with()
    releases.record.assert_called_once_with("WebKit", "27.2 (playwright 1.65.2)", 1)


def test_a_webkit_leg_whose_start_raises_not_installed_propagates_and_records_nothing() -> None:
    failure = WebKitNotInstalled(Path("/browsers"), True)
    webkit = create_autospec(WebKit, spec_set=True, instance=True)
    webkit.start.side_effect = failure
    releases = create_autospec(ReleaseLines, spec_set=True, instance=True)
    starting = drive_webkit(webkit=webkit, releases=releases, **hands())
    with pytest.raises(WebKitNotInstalled) as raised, starting:
        pass
    assert raised.value is failure
    releases.record.assert_not_called()


def test_a_failing_body_still_closes_the_webkit_session_once() -> None:
    session = session_of()
    releases = create_autospec(ReleaseLines, spec_set=True, instance=True)
    starting = drive_webkit(webkit=webkit_starting(session), releases=releases, **hands())
    with pytest.raises(RuntimeError, match="the body failed"), starting:
        raise RuntimeError("the body failed")
    session.close.assert_called_once_with()


def test_a_body_that_ends_normally_closes_the_webkit_session_once() -> None:
    session = session_of()
    releases = create_autospec(ReleaseLines, spec_set=True, instance=True)
    with drive_webkit(webkit=webkit_starting(session), releases=releases, **hands()):
        pass
    session.close.assert_called_once_with()


def test_the_webkit_leg_opens_the_trackers_loopback_address_through_its_session() -> None:
    session = session_of()
    releases = create_autospec(ReleaseLines, spec_set=True, instance=True)
    starting = drive_webkit(webkit=webkit_starting(session), releases=releases, **hands())
    with starting as browser:
        browser.open("/")
    session.open.assert_called_once_with(f"http://127.0.0.1:{TRACKER_PORT}/")


def test_the_release_is_recorded_once_before_the_yield_with_its_count_and_not_at_all_when_the_start_fails() -> (
    None
):
    releases = create_autospec(ReleaseLines, spec_set=True, instance=True)
    with driven(releases=releases, clock=clock_past_the_bound()):
        releases.record.assert_called_once_with("Chrome", RELEASE, 1)
    releases.record.assert_called_once_with("Chrome", RELEASE, 1)

    not_started = create_autospec(ReleaseLines, spec_set=True, instance=True)
    drivers = create_autospec(Drivers, spec_set=True, instance=True)
    drivers.remote.side_effect = BrowserDidNotStart("Chrome", "driver gone")
    with pytest.raises(BrowserDidNotStart), driven(drivers=drivers, releases=not_started):
        pass
    not_started.record.assert_not_called()


def missing_session() -> Session:
    session = session_of()
    session.start_press_reached.return_value = False
    return session


def test_a_container_leg_whose_first_press_misses_asks_the_drivers_again_in_the_same_container() -> (
    None
):
    engine = engine_with()
    opened = way_across_giving()
    drivers = create_autospec(Drivers, spec_set=True, instance=True)
    drivers.remote.side_effect = [missing_session(), session_of()]
    with driven(engine=engine, drivers=drivers, opened=opened, clock=clock_past_the_bound()):
        pass
    expected = call(
        browser="Chrome", driver_address=("127.0.0.1", PUBLISHED_PORT), proxy_port=PROXY_PORT
    )
    assert drivers.remote.call_args_list == [expected, expected]
    opened.assert_called_once()
    paths = [(c.args[0], c.args[1]) for c in engine.request.call_args_list]
    assert paths.count(("GET", "/images/json")) == 1
    assert paths.count(("POST", "/containers/create")) == 1


def test_a_container_leg_removes_its_container_and_closes_every_session_when_every_launch_misses() -> (
    None
):
    engine = engine_with()
    sessions = [missing_session() for _ in range(LAUNCH_LIMIT)]
    drivers = create_autospec(Drivers, spec_set=True, instance=True)
    drivers.remote.side_effect = sessions
    releases = create_autospec(ReleaseLines, spec_set=True, instance=True)
    with (
        pytest.raises(StartPressMissed),
        driven(engine=engine, drivers=drivers, releases=releases, clock=clock_past_the_bound()),
    ):
        pass
    for session in sessions:
        session.close.assert_called_once_with()
    assert deleted(engine)
    releases.record.assert_not_called()


def test_a_container_leg_records_its_release_with_two_launches_after_one_miss() -> None:
    drivers = create_autospec(Drivers, spec_set=True, instance=True)
    drivers.remote.side_effect = [missing_session(), session_of()]
    releases = create_autospec(ReleaseLines, spec_set=True, instance=True)
    with driven(drivers=drivers, releases=releases, clock=clock_past_the_bound()):
        pass
    releases.record.assert_called_once_with("Chrome", RELEASE, 2)


def test_a_webkit_leg_whose_first_press_misses_starts_the_adapter_again_and_closes_the_first_session() -> (
    None
):
    first, second = missing_session(), session_of("27.2 (playwright 1.65.2)")
    webkit = create_autospec(WebKit, spec_set=True, instance=True)
    webkit.start.side_effect = [first, second]
    releases = create_autospec(ReleaseLines, spec_set=True, instance=True)
    hands_over = {**hands(), "clock": clock_past_the_bound()}
    with drive_webkit(webkit=webkit, releases=releases, **hands_over):
        pass
    assert webkit.start.call_count == 2
    first.close.assert_called_once_with()
    releases.record.assert_called_once_with("WebKit", "27.2 (playwright 1.65.2)", 2)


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
    def proxy(ports: TrackerPorts) -> Iterator[int]:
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
    releases.record.side_effect = lambda browser, version, launches: steps.append(
        "release recorded"
    )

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


def test_drive_in_container_hands_way_across_the_registry() -> None:
    opened = way_across_giving()
    ports = registry_of(TRACKER_PORT)
    with driven(opened=opened, ports=ports):
        pass
    opened.assert_called_once_with(ports)


def test_drive_webkit_and_drive_in_container_hand_the_driven_browser_the_registry_and_the_clock() -> (
    None
):
    ports = registry_of(TRACKER_PORT, SECOND_PORT)
    clock = clock_past_the_bound()
    webkit_session = session_of()
    webkit_session.count.return_value = 0
    for starting in (
        driven(drivers=drivers_starting(webkit_session), ports=ports, clock=clock),
        drive_webkit(
            webkit=webkit_starting(webkit_session),
            releases=create_autospec(ReleaseLines, spec_set=True, instance=True),
            tracker_port=TRACKER_PORT,
            tracker_ports=ports,
            clock=clock,
        ),
    ):
        webkit_session.open.reset_mock()
        with starting as browser:
            browser.go(f"http://127.0.0.1:{SECOND_PORT}/")
            with pytest.raises(WaitedPastBound):
                browser.expect_count(css("li"), 1)
        webkit_session.open.assert_called_once_with(f"http://127.0.0.1:{SECOND_PORT}/")


def browser_over(
    session: BrowserSession, *, ports: TrackerPorts | None = None, clock: Clock | None = None
) -> DrivenBrowser:
    """A driven browser over a checked mock of the port, with the tracker at the one port open."""
    return DrivenBrowser(
        session,
        tracker_port=TRACKER_PORT,
        tracker_ports=ports or registry_of(TRACKER_PORT, SECOND_PORT),
        clock=clock or clock_of(),
        release=RELEASE,
    )


def port_mock() -> BrowserSession:
    return create_autospec(BrowserSession, spec_set=True, instance=True)


TARGET = css("li")


def test_go_opens_an_address_at_an_open_port() -> None:
    session = port_mock()
    browser_over(session).go(f"http://127.0.0.1:{SECOND_PORT}/projects/1?x=2")
    session.open.assert_called_once_with(f"http://127.0.0.1:{SECOND_PORT}/projects/1?x=2")


@pytest.mark.parametrize(
    "address",
    [
        f"http://127.0.0.1:{CLOSED_PORT}/",
        f"http://example.invalid:{TRACKER_PORT}/",
        f"http://localhost:{TRACKER_PORT}/",
        f"https://127.0.0.1:{TRACKER_PORT}/",
    ],
)
def test_go_raises_not_a_tracker_address_and_opens_nothing_for_a_closed_port_another_host_and_localhost(
    address: str,
) -> None:
    session = port_mock()
    with pytest.raises(NotATrackerAddress) as raised:
        browser_over(session).go(address)
    assert address in str(raised.value)
    session.open.assert_not_called()


ONE_ELEMENT_READS: list[tuple[str, Callable[[DrivenBrowser], object]]] = [
    ("text", lambda b: b.text(TARGET)),
    ("rendered_text", lambda b: b.rendered_text(TARGET)),
    ("attribute", lambda b: b.attribute(TARGET, "href")),
    ("property_of", lambda b: b.property_of(TARGET, "checked")),
    ("is_focused", lambda b: b.is_focused(TARGET)),
]


@pytest.mark.parametrize(("name", "read"), ONE_ELEMENT_READS, ids=[n for n, _ in ONE_ELEMENT_READS])
def test_each_one_element_read_raises_not_on_page_on_zero_matches_and_on_two(
    name: str, read: Callable[[DrivenBrowser], object]
) -> None:
    for matches in (0, 2):
        session = port_mock()
        session.count.return_value = matches
        with pytest.raises(NotOnPage) as raised:
            read(browser_over(session))
        assert TARGET.describe() in str(raised.value)


def test_each_one_element_read_answers_what_the_one_match_holds() -> None:
    session = port_mock()
    session.count.return_value = 1
    session.texts.return_value = ["text content"]
    session.rendered_texts.return_value = ["rendered"]
    session.dom_attribute.return_value = None
    session.dom_properties.return_value = [True]
    session.focused.return_value = True
    browser = browser_over(session)
    assert browser.text(TARGET) == "text content"
    assert browser.rendered_text(TARGET) == "rendered"
    assert browser.attribute(TARGET, "href") is None
    assert browser.property_of(TARGET, "checked") is True
    assert browser.is_focused(TARGET) is True
    session.dom_attribute.assert_called_once_with(TARGET, "href")
    session.dom_properties.assert_called_once_with(TARGET, "checked")


def test_properties_of_answers_one_entry_for_each_match_with_no_count_of_one_asked() -> None:
    session = port_mock()
    session.dom_properties.return_value = ["a", "b"]
    assert browser_over(session).properties_of(TARGET, "id") == ["a", "b"]
    session.dom_properties.assert_called_once_with(TARGET, "id")


PASS_THROUGHS: list[tuple[str, tuple[object, ...]]] = [
    ("reload", ()),
    ("address", ()),
    ("title", ()),
    ("content", ()),
    ("count", (TARGET,)),
    ("texts", (TARGET,)),
    ("value", (TARGET,)),
    ("computed_style", (TARGET, "color")),
    ("focused_property", ("id",)),
    ("loads", ()),
    ("fill", (TARGET, "x")),
    ("type_keys", (TARGET, "xy")),
    ("press", (TARGET, "Enter")),
]


@pytest.mark.parametrize(("name", "arguments"), PASS_THROUGHS, ids=[n for n, _ in PASS_THROUGHS])
def test_each_pass_through_forwards_its_arguments_to_the_session_and_returns_what_the_session_answered(
    name: str, arguments: tuple[object, ...]
) -> None:
    session = port_mock()
    answer = None if name in ("reload", "fill", "type_keys", "press") else object()
    getattr(session, name).return_value = answer
    assert getattr(browser_over(session), name)(*arguments) is answer
    getattr(session, name).assert_called_once_with(*arguments)


def recording_session(steps: list[str], *, replaced_after: int = 1) -> BrowserSession:
    """A session mock that records the order of the marking, the act and the replacement check."""
    session = port_mock()
    tries = itertools.count(1)
    session.mark_document.side_effect = lambda mark: steps.append(f"mark {mark}")
    session.click.side_effect = lambda target: steps.append("click")
    session.press.side_effect = lambda target, key: steps.append(f"press {key}")
    session.document_replaced.side_effect = lambda mark: (
        steps.append(f"replaced? {mark}") or next(tries) >= replaced_after
    )
    return session


def test_click_to_load_calls_mark_document_click_and_document_replaced_in_that_order_with_one_mark() -> (
    None
):
    steps: list[str] = []
    browser_over(recording_session(steps, replaced_after=2)).click_to_load(TARGET)
    assert steps == ["mark 1", "click", "replaced? 1", "replaced? 1"]


def test_press_to_load_does_the_same_with_press() -> None:
    steps: list[str] = []
    browser_over(recording_session(steps)).press_to_load(TARGET, "Enter")
    assert steps == ["mark 1", "press Enter", "replaced? 1"]


def test_two_loading_steps_use_two_different_marks() -> None:
    steps: list[str] = []
    browser = browser_over(recording_session(steps))
    browser.click_to_load(TARGET)
    browser.press_to_load(TARGET, "Enter")
    assert steps == ["mark 1", "click", "replaced? 1", "mark 2", "press Enter", "replaced? 2"]


def test_a_load_that_never_finishes_raises_waited_past_bound_naming_a_new_page() -> None:
    session = recording_session([], replaced_after=10**6)
    with pytest.raises(WaitedPastBound):
        browser_over(session, clock=clock_past_the_bound()).click_to_load(TARGET)


def holding(session: BrowserSession) -> DrivenBrowser:
    return browser_over(session)


def never_holding(session: BrowserSession) -> DrivenBrowser:
    return browser_over(session, clock=clock_past_the_bound())


def test_expect_text_passes_on_whitespace_around_the_text_and_fails_on_a_different_text() -> None:
    session = port_mock()
    session.count.return_value = 1
    session.texts.return_value = ["  Set up CI  "]
    holding(session).expect_text(TARGET, " Set up CI ")
    with pytest.raises(WaitedPastBound):
        never_holding(session).expect_text(TARGET, "Set up")


def test_expect_text_waits_until_the_text_arrives() -> None:
    session = port_mock()
    session.count.return_value = 1
    session.texts.side_effect = [["old"], ["old"], ["new"]]
    clock = clock_of()
    browser_over(session, clock=clock).expect_text(TARGET, "new")
    assert clock.sleep.call_count == 2


def test_expect_texts_fails_on_a_different_count() -> None:
    session = port_mock()
    session.texts.return_value = [" a ", "b"]
    holding(session).expect_texts(TARGET, ["a", "b"])
    for expected in (["a"], ["a", "b", "c"], ["a", "c"]):
        with pytest.raises(WaitedPastBound):
            never_holding(session).expect_texts(TARGET, expected)


def test_expect_no_text_fails_while_the_text_is_there() -> None:
    session = port_mock()
    session.count.return_value = 1
    session.texts.return_value = ["Some error here"]
    holding(session).expect_no_text(TARGET, "other")
    with pytest.raises(WaitedPastBound):
        never_holding(session).expect_no_text(TARGET, "error")


def test_an_expectation_waits_through_a_target_that_is_not_there_yet() -> None:
    session = port_mock()
    session.count.side_effect = [0, 1]
    session.texts.return_value = ["Alpha"]
    browser_over(session).expect_text(TARGET, "Alpha")


def test_expect_contains_text_expect_count_expect_value_expect_focused_expect_visible_and_expect_description_each_pass_when_the_matcher_holds_and_raise_waited_past_bound_when_it_never_does() -> (
    None
):
    def session_holding() -> BrowserSession:
        session = port_mock()
        session.count.return_value = 1
        session.texts.return_value = ["Set CI set up"]
        session.value.return_value = "abc"
        session.focused.return_value = True
        session.visible.return_value = True
        session.description.return_value = "  why  "
        return session

    session = session_holding()
    holding(session).expect_contains_text(TARGET, "CI set")
    holding(session).expect_value(TARGET, "abc")
    holding(session).expect_focused(TARGET)
    holding(session).expect_visible(TARGET)
    holding(session).expect_description(TARGET, "why")
    session.count.return_value = 3
    holding(session).expect_count(TARGET, 3)

    failing = port_mock()
    failing.count.return_value = 1
    failing.texts.return_value = ["Set CI set up"]
    failing.value.return_value = "abc"
    failing.focused.return_value = False
    failing.visible.return_value = False
    failing.description.return_value = "why"
    for expect in (
        lambda b: b.expect_contains_text(TARGET, "other"),
        lambda b: b.expect_count(TARGET, 2),
        lambda b: b.expect_value(TARGET, "ab"),
        lambda b: b.expect_focused(TARGET),
        lambda b: b.expect_visible(TARGET),
        lambda b: b.expect_description(TARGET, "wh"),
    ):
        with pytest.raises(WaitedPastBound):
            expect(never_holding(failing))


DESCRIBED = "element that the selector 'li' finds"
NEW_PAGE_WORDS = "a new page to replace this one and load completely"

# Each row is one wait and the `{expected}` the change text gives it, filled with the values the
# test hands the step: a value is written in straight single quotes exactly as given, spaces at its
# start and end included.
WAIT_WORDS: list[tuple[str, Callable[[DrivenBrowser], object], str]] = [
    (
        "text",
        lambda b: b.expect_text(TARGET, "  Alpha  "),
        f"exactly one {DESCRIBED} to have the text '  Alpha  '",
    ),
    (
        "contains_text",
        lambda b: b.expect_contains_text(TARGET, "Alpha"),
        f"exactly one {DESCRIBED} to have text that contains 'Alpha'",
    ),
    (
        "no_text",
        lambda b: b.expect_no_text(TARGET, "Alpha"),
        f"exactly one {DESCRIBED} to have text that doesn't contain 'Alpha'",
    ),
    (
        "count",
        lambda b: b.expect_count(TARGET, 3),
        f"the page to hold 3, counting each {DESCRIBED}",
    ),
    ("count_of_none", lambda b: b.expect_count(TARGET, 0), f"the page to hold no {DESCRIBED}"),
    ("texts_of_none", lambda b: b.expect_texts(TARGET, []), f"the page to hold no {DESCRIBED}"),
    (
        "texts_of_one",
        lambda b: b.expect_texts(TARGET, ["Alpha"]),
        f"the page to hold 1, counting each {DESCRIBED}, with the text 'Alpha'",
    ),
    (
        "texts_of_three",
        lambda b: b.expect_texts(TARGET, ["Alpha", "alpha", "beta"]),
        (
            f"the page to hold 3, counting each {DESCRIBED}, with the texts 'Alpha', 'alpha', "
            "'beta' in that order"
        ),
    ),
    (
        "value",
        lambda b: b.expect_value(TARGET, "Alpha"),
        f"exactly one {DESCRIBED} to hold the value 'Alpha'",
    ),
    ("no_value", lambda b: b.expect_value(TARGET, ""), f"exactly one {DESCRIBED} to hold no value"),
    (
        "focused",
        lambda b: b.expect_focused(TARGET),
        f"exactly one {DESCRIBED} to be the focused element",
    ),
    ("visible", lambda b: b.expect_visible(TARGET), f"exactly one {DESCRIBED} to be visible"),
    (
        "description",
        lambda b: b.expect_description(TARGET, "why"),
        f"exactly one {DESCRIBED} to have the accessible description 'why'",
    ),
    ("click_to_load", lambda b: b.click_to_load(TARGET), NEW_PAGE_WORDS),
    ("press_to_load", lambda b: b.press_to_load(TARGET, "Enter"), NEW_PAGE_WORDS),
]


@pytest.mark.parametrize(
    ("name", "wait", "expected"), WAIT_WORDS, ids=[name for name, _, _ in WAIT_WORDS]
)
def test_a_wait_that_never_holds_names_what_it_waited_for_in_the_change_texts_words(
    name: str, wait: Callable[[DrivenBrowser], object], expected: str
) -> None:
    session = port_mock()
    session.count.return_value = 2
    session.texts.return_value = ["one", "two"]
    session.value.return_value = "other"
    session.focused.return_value = False
    session.visible.return_value = False
    session.description.return_value = "other"
    session.document_replaced.return_value = False
    with pytest.raises(WaitedPastBound) as raised:
        wait(never_holding(session))
    assert raised.value.expected == expected
    assert str(raised.value) == (
        f"This step waited 15 seconds for {expected}. When the wait ended, that still wasn't true."
    )

"""Unit tests of the end-to-end harness's named failures (layer 1).

Checks SRS NFR-11 (the end-to-end run drives each of the three browsers) and acceptance criterion
AC-2 (the suite's end-to-end layer). NFDR QC-74 (the harness is replaceable behind its own
seams), QC-76 (a leg never builds or pulls an image) and QC-88 (the run reaches one container
runtime, through one socket) are the rules: every way a leg can fail to start is a named failure
that says what it must, so a leg that cannot start errors with a message a reader can act on.

Each test of the first seven failures asserts the facts a message must name, never the rest of the
sentence: the words are the Content Editor's. The tests of the six failures of a test's own tracker
and of a step assert their words in full, because the Content Editor fixed every one of them.
"""

from __future__ import annotations

from pathlib import Path

import pytest

from errors import AppError
from tests.e2e.failures import (
    BrowserDidNotStart,
    ImageNotBuilt,
    LaunchFailedAfterMiss,
    LegDidNotStart,
    NoImageName,
    NoPortForTracker,
    NoRuntime,
    NotATrackerAddress,
    NotOnPage,
    StartPressMissed,
    TrackerDidNotStart,
    TrackerDidNotStop,
    TrackerWroteNoFirstLine,
    UnreadableDockerHost,
    WaitedPastBound,
    WebKitNotInstalled,
    driver_not_ready_reason,
    runtime_status_reason,
)

MARKER = "# marker-under-test:"


def test_an_unreadable_docker_host_names_the_setting_the_value_and_both_forms():
    message = str(UnreadableDockerHost("tcp://127.0.0.1:2375"))
    assert "DOCKER_HOST" in message
    assert "tcp://127.0.0.1:2375" in message
    assert "with or without unix://" in message
    assert "full path" in message


@pytest.mark.parametrize("docker_host_set", [True, False])
def test_no_runtime_names_docker_host_and_the_socket_path_tried(docker_host_set):
    message = str(NoRuntime("/run/user/1000/podman/podman.sock", docker_host_set))
    assert "DOCKER_HOST" in message
    assert "/run/user/1000/podman/podman.sock" in message


def test_no_runtime_says_when_the_socket_is_the_default_one():
    unset = str(NoRuntime("/var/run/docker.sock", False))
    named = str(NoRuntime("/var/run/docker.sock", True))
    assert unset != named
    assert "empty or not set" in unset
    assert "empty or not set" not in named


def test_an_image_not_built_names_the_image_and_the_build_command():
    message = str(ImageNotBuilt("tracker18-chrome:e2e"))
    assert "tracker18-chrome:e2e" in message
    assert "images/build.sh" in message


@pytest.mark.parametrize("count", [0, 2])
def test_no_image_name_names_the_definition(count):
    message = str(NoImageName("images/chrome/Dockerfile", count, MARKER))
    assert "images/chrome/Dockerfile" in message
    assert MARKER in message


def test_no_image_name_tells_a_missing_name_from_a_repeated_one():
    assert str(NoImageName("d", 0, MARKER)) != str(NoImageName("d", 2, MARKER))


WEBKIT_INSTALL = "uv run playwright install webkit"
WEBKIT_INSTALL_WITH_DEPS = "uv run playwright install --with-deps webkit"
BROWSERS_PATH_SETTING = "PLAYWRIGHT_BROWSERS_PATH"


@pytest.mark.parametrize("browsers_path_set", [True, False])
def test_a_missing_webkit_build_names_both_setup_commands_and_the_folder_it_was_given(
    browsers_path_set,
):
    message = str(WebKitNotInstalled(Path("/browsers"), browsers_path_set))
    assert WEBKIT_INSTALL in message
    assert WEBKIT_INSTALL_WITH_DEPS in message
    assert str(Path("/browsers")) in message


def test_a_missing_webkit_build_keeps_the_folder_and_the_flag_it_was_built_with():
    failure = WebKitNotInstalled(Path("/browsers"), True)
    assert failure.folder == Path("/browsers")
    assert failure.browsers_path_set is True


def test_a_missing_webkit_build_names_the_setting_as_what_chose_the_folder_when_it_was_set():
    message = str(WebKitNotInstalled(Path("/browsers"), True))
    assert BROWSERS_PATH_SETTING in message
    assert "because PLAYWRIGHT_BROWSERS_PATH is set" in message


def test_a_missing_webkit_build_says_the_folder_is_the_default_and_names_the_setting_that_chooses_another_when_unset():
    unset = str(WebKitNotInstalled(Path("/browsers"), False))
    named = str(WebKitNotInstalled(Path("/browsers"), True))
    assert unset != named
    assert BROWSERS_PATH_SETTING in unset
    assert "default folder" in unset
    assert "empty or not set" in unset
    assert "default folder" not in named


def test_a_missing_webkit_build_never_branches_on_the_operating_system():
    """Both messages name the Linux form as the Linux one, so neither is chosen by the machine."""
    for browsers_path_set in (True, False):
        message = str(WebKitNotInstalled(Path("/browsers"), browsers_path_set))
        assert "on Linux with " + WEBKIT_INSTALL_WITH_DEPS in message


def test_a_webkit_failure_to_start_names_webkit_and_ends_with_the_error():
    failure = BrowserDidNotStart("WebKit", "first line\nsecond line")
    assert "WebKit" in str(failure)
    assert str(failure).endswith("first line\nsecond line")


def test_a_browser_failure_carries_the_error():
    failure = BrowserDidNotStart("Firefox", "the session was not created")
    assert "the session was not created" in str(failure)
    assert "Firefox" in str(failure)


def test_a_tracker_failure_carries_what_the_child_wrote():
    failure = TrackerDidNotStart("another tracker is already running\n")
    assert "another tracker is already running" in str(failure)


def test_a_tracker_failure_with_no_output_says_it_printed_nothing():
    silent = str(TrackerDidNotStart(""))
    assert "nothing" in silent
    assert silent != str(TrackerDidNotStart("something"))


def test_the_driver_not_ready_reason_names_the_bound():
    assert "30" in driver_not_ready_reason(30)


def test_the_runtime_status_reason_names_the_status_and_carries_the_message():
    reason = runtime_status_reason(409, "name already in use")
    assert "409" in reason
    assert reason.endswith("name already in use")


def test_the_runtime_status_reason_leaves_the_second_line_out_when_the_runtime_gave_none():
    reason = runtime_status_reason(500, "")
    assert "500" in reason
    assert "\n" not in reason


@pytest.mark.parametrize(
    "failure",
    [
        UnreadableDockerHost("x"),
        NoRuntime("/s", True),
        ImageNotBuilt("i"),
        NoImageName("d", 0, MARKER),
        WebKitNotInstalled(Path("/f"), True),
        BrowserDidNotStart("Chrome", "e"),
        TrackerDidNotStart("o"),
        StartPressMissed("WebKit", 5, "27.2 (playwright 1.65.2)"),
        LaunchFailedAfterMiss(BrowserDidNotStart("WebKit", "e"), 2),
    ],
    ids=lambda failure: type(failure).__name__,
)
def test_every_harness_failure_is_a_leg_failure_and_an_app_error(failure):
    assert isinstance(failure, LegDidNotStart)
    assert isinstance(failure, AppError)


NEW_FAILURES = [
    TrackerWroteNoFirstLine("o"),
    NoPortForTracker(),
    TrackerDidNotStop("http://127.0.0.1:52114", 10.0),
    NotOnPage("element that the selector 'main b' finds", 0),
    WaitedPastBound("the page to hold no element that the selector 'main b' finds", 15),
    NotATrackerAddress("http://localhost:8018/"),
]


@pytest.mark.parametrize("failure", NEW_FAILURES, ids=lambda failure: type(failure).__name__)
def test_each_new_failure_derives_from_app_error_and_not_from_leg_did_not_start(failure):
    assert isinstance(failure, AppError)
    assert not isinstance(failure, LegDidNotStart)


def test_tracker_wrote_no_first_line_carries_what_the_tracker_wrote():
    failure = TrackerWroteNoFirstLine("another tracker is already running\n")
    assert str(failure) == (
        "A tracker this test started didn't print a whole first line. "
        "What it printed instead is after this line.\nanother tracker is already running\n"
    )
    assert failure.output == "another tracker is already running\n"


def test_tracker_wrote_no_first_line_says_it_printed_nothing_when_it_wrote_nothing():
    assert str(TrackerWroteNoFirstLine("")) == (
        "A tracker this test started didn't print a whole first line. It printed nothing."
    )


def test_no_port_for_tracker_message_is_change_texts_words():
    assert str(NoPortForTracker()) == (
        "The end-to-end run couldn't find a port for a tracker this test needed. "
        "Each port the machine offered was 8018 or one the run had already used. "
        "No tracker was started."
    )


def test_tracker_did_not_stop_names_the_address_and_the_seconds():
    failure = TrackerDidNotStop("http://127.0.0.1:52114", 10.0)
    assert str(failure) == (
        "A tracker this test started at http://127.0.0.1:52114 didn't stop when it was sent "
        "the signal Ctrl-C sends. It was still running 10 seconds later, so the end-to-end "
        "run killed it."
    )
    assert failure.address == "http://127.0.0.1:52114"
    assert failure.seconds == 10.0


@pytest.mark.parametrize(
    ("seconds", "written"),
    [(10.0, "10 seconds"), (1.0, "1 second"), (0.5, "0.5 seconds"), (15, "15 seconds")],
)
def test_a_number_of_seconds_is_written_whole_when_it_is_whole_and_one_second_is_singular(
    seconds, written
):
    assert f"still running {written} later" in str(TrackerDidNotStop("http://127.0.0.1:1", seconds))
    assert f"waited {written} for" in str(WaitedPastBound("a page", seconds))


def test_not_on_page_says_none_was_found_for_a_count_of_zero_and_that_several_were_for_more():
    target = "visible button whose name contains 'Create' in any letter case"
    assert (
        str(NotOnPage(target, 0)) == f"This step needs exactly one {target}, and the page has none."
    )
    assert str(NotOnPage(target, 2)) == f"This step needs exactly one {target}, and the page has 2."
    assert NotOnPage(target, 2).count == 2
    assert NotOnPage(target, 2).target == target


@pytest.mark.parametrize(
    "expected",
    [
        "a new page to replace this one and load completely",
        "the page at http://127.0.0.1:52114/projects to load completely",
    ],
)
def test_waited_past_bound_names_what_was_waited_for_and_the_seconds(expected):
    failure = WaitedPastBound(expected, 15)
    assert str(failure) == (
        f"This step waited 15 seconds for {expected}. When the wait ended, that still wasn't true."
    )
    assert failure.expected == expected
    assert failure.seconds == 15


def test_not_a_tracker_address_names_the_address():
    address = "http://localhost:8018/"
    failure = NotATrackerAddress(address)
    assert str(failure) == (
        f"This test asked the browser to open {address}, which isn't the address of a running "
        "tracker the end-to-end run started. The browser opened nothing."
    )
    assert failure.address == address


WEBKIT_RELEASE = "27.2 (playwright 1.65.2)"


def test_a_missed_press_failure_names_the_browser_the_missed_press_the_count_and_the_release():
    assert str(StartPressMissed("WebKit", 5, WEBKIT_RELEASE)) == (
        "WebKit didn't start, because on every launch its first pointer press missed the button "
        "it was aimed at. The run made 5 launches, and the release it drove is "
        "27.2 (playwright 1.65.2). Start the end-to-end run again the same way you started "
        "this one."
    )
    assert str(StartPressMissed("Chrome", 5, "158.0.8127.36")) == (
        "Chrome didn't start, because on every launch its first pointer press missed the button "
        "it was aimed at. The run made 5 launches, and the release it drove is 158.0.8127.36. "
        "Start the end-to-end run again the same way you started this one."
    )


def test_a_missed_press_failure_names_a_new_end_to_end_run_as_the_step():
    message = str(StartPressMissed("WebKit", 5, WEBKIT_RELEASE))
    assert "Start the end-to-end run again the same way you started this one." in message
    assert "playwright install" not in message
    assert "images/build.sh" not in message


def test_a_missed_press_failure_keeps_its_browser_its_launches_and_its_release():
    failure = StartPressMissed("WebKit", 5, WEBKIT_RELEASE)
    assert failure.browser == "WebKit"
    assert failure.launches == 5
    assert failure.release == WEBKIT_RELEASE


def test_a_failure_after_a_miss_starts_with_the_wrapped_failures_message_unchanged_and_holds_the_count():
    wrapped = BrowserDidNotStart("WebKit", "the library said no\nin two lines")
    failure = LaunchFailedAfterMiss(wrapped, 2)
    assert str(failure) == (
        f"{wrapped}\nThe run made 2 launches of this browser, and on each launch before the "
        "last, its first pointer press missed."
    )
    assert str(failure).startswith(str(wrapped))
    assert failure.error is wrapped
    assert failure.launches == 2

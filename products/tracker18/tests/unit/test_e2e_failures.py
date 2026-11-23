"""Unit tests of the end-to-end harness's named failures (layer 1).

Checks SRS NFR-11 (the end-to-end run drives each of the three browsers) and acceptance criterion
AC-2 (the suite's end-to-end layer). NFDR QC-74 (the harness is replaceable behind its own
seams), QC-76 (a leg never builds or pulls an image) and QC-88 (the run reaches one container
runtime, through one socket) are the rules: every way a leg can fail to start is a named failure
that says what it must, so a leg that cannot start errors with a message a reader can act on.

Each test asserts the facts a message must name, never the rest of the sentence: the words are the
Content Editor's.
"""

from __future__ import annotations

from pathlib import Path

import pytest

from errors import AppError
from tests.e2e.failures import (
    BrowserDidNotStart,
    ImageNotBuilt,
    LegDidNotStart,
    NoImageName,
    NoRuntime,
    SafariDidNotStart,
    TrackerDidNotStart,
    UnreadableDockerHost,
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


@pytest.mark.parametrize("error", ["boom", "driver said no\nin two lines", ""])
def test_a_safari_failure_always_names_safaridriver_enable_and_carries_the_error(error):
    failure = SafariDidNotStart(error)
    assert "safaridriver --enable" in str(failure)
    assert str(failure).endswith(error)
    assert failure.error == error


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
        SafariDidNotStart("e"),
        WebKitNotInstalled(Path("/f"), True),
        BrowserDidNotStart("Chrome", "e"),
        TrackerDidNotStart("o"),
    ],
    ids=lambda failure: type(failure).__name__,
)
def test_every_harness_failure_is_a_leg_failure_and_an_app_error(failure):
    assert isinstance(failure, LegDidNotStart)
    assert isinstance(failure, AppError)

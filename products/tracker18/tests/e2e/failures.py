"""The end-to-end harness's named failures: one for each way a leg, a tracker or a step can fail.

Serves SRS NFR-11 and acceptance criterion AC-2. NFDR QC-74 keeps the harness behind its own
seams, QC-76 has a leg fail where it would otherwise build or pull an image, QC-82 has a leg that
cannot start error instead of skip, which the missing WebKit build is the case of, and QC-88 has
the run reach one container runtime through one socket. Every failure derives from the product's
single base error, and pytest reports one raised in a fixture's setup as an error of each of that
leg's tests, never as a skip.

Each failure composes its own message from the fields it is given. The words are the Content
Editor's, taken as written, so a change of wording is a change to that text and to this module
alone. The failures of a test's own tracker and of a step do not derive from `LegDidNotStart`:
no leg failed to start, and each is raised in the test it belongs to.
"""

from __future__ import annotations

from pathlib import Path

from errors import AppError
from tests.e2e.releases import launch_count

LEG_START_PREFIX = "This browser didn't start, because"
TRACKER_FIRST_LINE_HEAD = "A tracker this test started didn't print a whole first line."
BROWSERS_PATH_SETTING = "PLAYWRIGHT_BROWSERS_PATH"
WEBKIT_INSTALL = "uv run playwright install webkit"
WEBKIT_INSTALL_WITH_DEPS = "uv run playwright install --with-deps webkit"


class LegDidNotStart(AppError):
    """The one base of every harness failure: a browser or the run's tracker could not start."""


class UnreadableDockerHost(LegDidNotStart):
    """The setting that names the runtime's socket holds a value in neither form."""

    def __init__(self, value: str) -> None:
        self.value = value
        super().__init__(
            f"{LEG_START_PREFIX} DOCKER_HOST is set to '{value}', which isn't a form the "
            "end-to-end run reads. Set DOCKER_HOST to the full path of your container runtime's "
            "socket, with or without unix:// before it."
        )


class NoRuntime(LegDidNotStart):
    """No container runtime answered at the socket the run tried."""

    def __init__(self, socket: str, docker_host_set: bool) -> None:
        self.socket = socket
        self.docker_host_set = docker_host_set
        if docker_host_set:
            message = (
                f"{LEG_START_PREFIX} no container runtime answered at {socket}, the socket "
                "DOCKER_HOST names. Start the container runtime that offers that socket, or set "
                "DOCKER_HOST to the full path of your runtime's socket."
            )
        else:
            message = (
                f"{LEG_START_PREFIX} no container runtime answered at {socket}. That is the "
                "socket the run uses when DOCKER_HOST is empty or not set. Start your container "
                "runtime, or set DOCKER_HOST to the full path of its socket."
            )
        super().__init__(message)


class ImageNotBuilt(LegDidNotStart):
    """The runtime holds no image under the name the browser's build definition gives."""

    def __init__(self, image: str) -> None:
        self.image = image
        super().__init__(
            f"{LEG_START_PREFIX} no image named {image} is stored in the container runtime. "
            "Nothing was built or pulled. Build it with images/build.sh, then start the "
            "end-to-end run again."
        )


class NoImageName(LegDidNotStart):
    """A build definition names no image, or names more than one."""

    def __init__(self, definition: str, count: int, marker: str) -> None:
        self.definition = definition
        self.count = count
        if count == 0:
            message = (
                f"{LEG_START_PREFIX} its build definition at {definition} names no image. Give "
                f"it one line that starts '{marker}' followed by the image's name and tag."
            )
        else:
            message = (
                f"{LEG_START_PREFIX} its build definition at {definition} has more than one "
                f"line that starts '{marker}'. Keep one of those lines and remove the others."
            )
        super().__init__(message)


class WebKitNotInstalled(LegDidNotStart):
    """The WebKit build this run needs is not in the folder Playwright looked in.

    The message says what chose that folder, and never branches on the operating system.
    """

    def __init__(self, folder: Path, browsers_path_set: bool) -> None:
        self.folder = folder
        self.browsers_path_set = browsers_path_set
        head = f"WebKit didn't start, because the WebKit build this run needs isn't in {folder}."
        if browsers_path_set:
            reason = f"Playwright looked there because {BROWSERS_PATH_SETTING} is set."
            way_out = (
                f"To use a folder that already holds the build, set {BROWSERS_PATH_SETTING} to "
                "that folder instead."
            )
        else:
            reason = (
                f"Playwright looked there because {BROWSERS_PATH_SETTING} is empty or not set, so "
                "it used its default folder for this machine."
            )
            way_out = (
                f"To have the run look in another folder, set {BROWSERS_PATH_SETTING} to that "
                "folder."
            )
        super().__init__(
            f"{head} {reason} Nothing was downloaded. Install the build once with "
            f"{WEBKIT_INSTALL}, or on Linux with {WEBKIT_INSTALL_WITH_DEPS}. On Linux that form "
            "also installs the system libraries the build needs, and asks for administrator "
            "rights. Run it with the network on, from the shell you start the end-to-end run "
            f"from, then start the end-to-end run again. {way_out}"
        )


class BrowserDidNotStart(LegDidNotStart):
    """Chrome, Firefox or WebKit did not start, for a reason no other failure names."""

    def __init__(self, browser: str, error: object) -> None:
        self.browser = browser
        self.error = error
        super().__init__(
            f"{browser} didn't start. The message its start ended with is printed after this "
            f"line.\n{error}"
        )


class StartPressMissed(LegDidNotStart):
    """A browser's first pointer press missed its button on every launch the run made."""

    def __init__(self, browser: str, launches: int, release: str) -> None:
        self.browser = browser
        self.launches = launches
        self.release = release
        super().__init__(
            f"{browser} didn't start, because on every launch its first pointer press missed the "
            f"button it was aimed at. The run made {launch_count(launches)}, and the release it "
            f"drove is {release}. Start the end-to-end run again the same way you started this one."
        )


class LaunchFailedAfterMiss(LegDidNotStart):
    """A launch ended in a failure the run already names, after an earlier press had missed."""

    def __init__(self, error: LegDidNotStart, launches: int) -> None:
        self.error = error
        self.launches = launches
        super().__init__(
            f"{error}\nThe run made {launch_count(launches)} of this browser, and on each launch "
            "before the last, its first pointer press missed."
        )


class TrackerDidNotStart(LegDidNotStart):
    """The run's own tracker ended, or printed no ready line in time."""

    def __init__(self, output: str) -> None:
        self.output = output
        head = "The end-to-end run's own tracker didn't print the line that says it's running."
        if output:
            super().__init__(f"{head} What it printed instead is after this line.\n{output}")
        else:
            super().__init__(f"{head} It printed nothing.")


class TrackerWroteNoFirstLine(AppError):
    """A test's own tracker ended, or wrote no whole first line within the bound."""

    def __init__(self, output: str) -> None:
        self.output = output
        if output:
            super().__init__(
                f"{TRACKER_FIRST_LINE_HEAD} What it printed instead is after this line.\n{output}"
            )
        else:
            super().__init__(f"{TRACKER_FIRST_LINE_HEAD} It printed nothing.")


class NoPortForTracker(AppError):
    """Every port the probe offered within its tries was the operator's or one already used."""

    def __init__(self) -> None:
        super().__init__(
            "The end-to-end run couldn't find a port for a tracker this test needed. Each port "
            "the machine offered was 8018 or one the run had already used. No tracker was started."
        )


class TrackerDidNotStop(AppError):
    """A test's own tracker was still running when the bound after its SIGINT passed."""

    def __init__(self, address: str, seconds: float) -> None:
        self.address = address
        self.seconds = seconds
        super().__init__(
            f"A tracker this test started at {address} didn't stop when it was sent the signal "
            f"Ctrl-C sends. It was still running {_seconds_words(seconds)} later, so the "
            "end-to-end run killed it."
        )


class NotOnPage(AppError):
    """A step that reads or acts on one element found none of what it looked for, or several."""

    def __init__(self, target: str, count: int) -> None:
        self.target = target
        self.count = count
        found = "none" if count == 0 else str(count)
        super().__init__(f"This step needs exactly one {target}, and the page has {found}.")


class WaitedPastBound(AppError):
    """A wait whose condition did not hold within its bound."""

    def __init__(self, expected: str, seconds: float) -> None:
        self.expected = expected
        self.seconds = seconds
        super().__init__(
            f"This step waited {_seconds_words(seconds)} for {expected}. "
            "When the wait ended, that still wasn't true."
        )


class NotATrackerAddress(AppError):
    """A test asked the browser to open an address that is not a running tracker's."""

    def __init__(self, address: str) -> None:
        self.address = address
        super().__init__(
            f"This test asked the browser to open {address}, which isn't the address of a "
            "running tracker the end-to-end run started. The browser opened nothing."
        )


def _seconds_words(seconds: float) -> str:
    """A bound as the harness prints it: whole numbers whole, and 1 as a second."""
    number = str(int(seconds)) if float(seconds).is_integer() else str(seconds)
    return "1 second" if number == "1" else f"{number} seconds"


def driver_not_ready_reason(seconds: int) -> str:
    """The reason line for a driver that did not report itself ready within the run's bound."""
    return f"The driver in the container didn't say it was ready within {seconds} seconds."


def runtime_status_reason(status: int, message: str) -> str:
    """The reason lines for a runtime answer outside success; the second line only when given."""
    head = f"The container runtime answered a request with status {status}."
    return f"{head}\n{message}" if message else head

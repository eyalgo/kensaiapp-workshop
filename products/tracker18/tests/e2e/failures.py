"""The end-to-end harness's named failures: one for each way a leg or the run's tracker can fail.

Serves SRS NFR-11 and acceptance criterion AC-2. NFDR QC-74 keeps the harness behind its own
seams, QC-76 has a leg fail where it would otherwise build or pull an image, QC-82 has a leg that
cannot start error instead of skip, which the missing WebKit build is the case of, and QC-88 has
the run reach one container runtime through one socket. Every failure derives from the product's single
base error, and pytest reports one raised in a fixture's setup as an error of each of that leg's
tests, never as a skip.

Each failure composes its own message from the fields it is given. The words are the Content
Editor's, taken as written, so a change of wording is a change to that text and to this module
alone.
"""

from __future__ import annotations

from pathlib import Path

from errors import AppError

LEG_START_PREFIX = "This browser didn't start, because"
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


class SafariDidNotStart(LegDidNotStart):
    """Safari's driver started no session, for any reason."""

    def __init__(self, error: object) -> None:
        self.error = error
        super().__init__(
            "Safari didn't start. The message its start ended with is printed after this line. "
            "If Safari's driver isn't turned on, turn it on with safaridriver --enable, then "
            f"start the end-to-end run again.\n{error}"
        )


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


class TrackerDidNotStart(LegDidNotStart):
    """The run's own tracker ended, or printed no ready line in time."""

    def __init__(self, output: str) -> None:
        self.output = output
        head = "The end-to-end run's own tracker didn't print the line that says it's running."
        if output:
            super().__init__(f"{head} What it printed instead is after this line.\n{output}")
        else:
            super().__init__(f"{head} It printed nothing.")


def driver_not_ready_reason(seconds: int) -> str:
    """The reason line for a driver that did not report itself ready within the run's bound."""
    return f"The driver in the container didn't say it was ready within {seconds} seconds."


def runtime_status_reason(status: int, message: str) -> str:
    """The reason lines for a runtime answer outside success; the second line only when given."""
    head = f"The container runtime answered a request with status {status}."
    return f"{head}\n{message}" if message else head

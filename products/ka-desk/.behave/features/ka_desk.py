"""ka-desk's test build, started for one scenario, and the page it serves, read in headless
Chromium.

The scenarios reach ka-desk only through the browser way in, through the test build of ADR-0009:
the build that serves ka-desk's web surface on the loopback address and carries its commands to the
real core (NFDR § 9, `Behave way in:` `browser`; NFDR QC-28). Nothing here reads the machine's own
login shell, `PATH`, settings or instances: every one of them is a fixture made in a scratch folder
of the scenario's own (NFDR § 9, "A test reads nothing of the machine").

What these scenarios rely on, and nothing more — the contract with the test build:

1. **The build.** The test build is what `cargo build -p ka-desk-app --features test-bridge` makes,
   run from the product's folder, as ADR-0009 and QC-28 name it. That one command makes a program
   that serves the surface on its own. The program is the `ka-desk-app` executable cargo reports.
2. **The start.** The program is started with no argument (QC-25), from a scratch folder, with only
   these environment variables:
   - `HOME` — a fresh temporary home. The settings file is under its `Library/Application Support`.
   - `PATH` — the `PATH` ka-desk is opened with.
   - `TMPDIR`, `LANG`.
   - `KA_DESK_TEST_LOGIN_SHELL` — the program that stands for the owner's login shell, the shell
     the owner's account record names.
   - `KA_DESK_TEST_FOLDER_CHOICE` — a file that stands for the owner's answer to macOS's folder
     chooser. Each time the chooser opens, the test build's fake chooser answers with the folder
     the file's first line names, or with a cancel when the file is absent or empty.
   - `KA_DESK_TEST_HELP_RECORD` — a file the test build's fake native help service adds a line to
     for each address it is handed, in place of the owner's browser.
3. **The address.** Once it serves its page, the program prints one line on standard output that
   begins `ka-desk test bridge: ` and ends with the page's address on the loopback address.
4. **The quit.** SIGTERM to the program's process group quits ka-desk.

The `cargo build` runs once in a Behave run. When it fails, every scenario that opens ka-desk fails
on it, with cargo's own words.
"""

from __future__ import annotations

import json
import os
import queue
import re
import shutil
import signal
import stat
import subprocess
import tempfile
import threading
from collections.abc import Iterable
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any

from browser_way_in import (
    CHROMIUM_MISSING,
    LIBRARIES_MISSING,
    MISSING_BROWSER_SIGN,
    MISSING_LIBRARIES_SIGNS,
    ChromiumMissing,
    LibrariesMissing,
)
from playwright.sync_api import Browser, Error, Page, Playwright, Request, Route, sync_playwright

# features/ -> .behave/ -> the product's folder, the one that holds Cargo.toml.
PRODUCT_FOLDER = Path(__file__).resolve().parent.parent.parent
TEST_BUILD_FEATURE = "test-bridge"
APP_PACKAGE = "ka-desk-app"
BRIDGE_LINE_START = "ka-desk test bridge: "

BUILD_TIMEOUT_SECONDS = 60 * 60
INSTALL_TIMEOUT_SECONDS = 15 * 60
ADDRESS_TIMEOUT_SECONDS = 90
STOP_TIMEOUT_SECONDS = 10
END_OF_OUTPUT = ""

KENSAIAPP_ADDRESS = "https://github.com/eyalgo/kensaiapp"
FONT_HOSTS = ("fonts.googleapis.com", "fonts.gstatic.com")
LOOPBACK_HOSTS = ("127.0.0.1", "localhost", "[::1]")

# The program names of the three tools KensaiApp needs, and the name each is shown by (CP-8, CP-10).
TOOL_PROGRAMS = {"Claude Code": "claude", "git": "git", "uv": "uv"}

# A token the owner's shell files export and print, and one an instance's `.env` holds beside its
# `CORE=` line. Neither may appear on the screen or in the settings file (CP-40).
SHELL_TOKEN = "ka-desk-scenario-shell-token-5f1c90"
ENV_TOKEN = "ka-desk-scenario-env-token-9b7e21"

# The six project state words no screen of this change shows (CP-4).
PROJECT_STATE_WORDS = (
    "Not read yet",
    "No journey yet",
    "waiting on you",
    "Walk running",
    "Resting",
    "State cannot be shown yet",
)

# The waiting colours no screen of this change uses (CP-58), as a browser computes them.
WAITING_COLOURS = ("rgb(210, 51, 15)", "rgb(179, 42, 12)")

CORE_ENTRIES = ("tools/locked_python.sh", "mcp/kensaiapp_server.py")


# ---------------------------------------------------------------------------------------------
# The build — once in a Behave run.


@dataclass
class _Build:
    executable: Path | None = None
    failure: str | None = None


_build: _Build | None = None


def _run(command: list[str], timeout: int) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        command,
        cwd=PRODUCT_FOLDER,
        stdin=subprocess.DEVNULL,
        capture_output=True,
        text=True,
        timeout=timeout,
        check=False,
    )


def _executable_from(cargo_output: str) -> Path | None:
    for line in cargo_output.splitlines():
        try:
            message = json.loads(line)
        except ValueError:
            continue
        if message.get("reason") != "compiler-artifact":
            continue
        target = message.get("target", {})
        if target.get("name") == APP_PACKAGE and "bin" in target.get("kind", []):
            executable = message.get("executable")
            if executable:
                return Path(executable)
    return None


def test_build() -> Path:
    """The test build's program, built once in the Behave run. Raises AssertionError, with cargo's
    own words, when it cannot be built."""
    global _build
    if _build is None:
        _build = _Build()
        try:
            if not (PRODUCT_FOLDER / "web" / "node_modules").is_dir():
                installed = _run(
                    ["pnpm", "--dir", "web", "install", "--frozen-lockfile"],
                    INSTALL_TIMEOUT_SECONDS,
                )
                if installed.returncode != 0:
                    _build.failure = (
                        "pnpm --dir web install --frozen-lockfile failed "
                        f"(status {installed.returncode}):\n{installed.stdout}\n{installed.stderr}"
                    )
            if _build.failure is None:
                built = _run(
                    [
                        "cargo",
                        "build",
                        "-p",
                        APP_PACKAGE,
                        "--features",
                        TEST_BUILD_FEATURE,
                        "--message-format=json-render-diagnostics",
                    ],
                    BUILD_TIMEOUT_SECONDS,
                )
                if built.returncode != 0:
                    _build.failure = (
                        f"cargo build -p {APP_PACKAGE} --features {TEST_BUILD_FEATURE} failed "
                        f"(status {built.returncode}):\n{built.stderr[-4000:]}"
                    )
                else:
                    _build.executable = _executable_from(built.stdout)
                    if _build.executable is None:
                        _build.failure = (
                            f"cargo build -p {APP_PACKAGE} --features {TEST_BUILD_FEATURE} "
                            f"reported no {APP_PACKAGE} executable."
                        )
        except (OSError, subprocess.TimeoutExpired) as error:
            _build.failure = f"The test build could not be made: {error}"
    if _build.failure is not None:
        raise AssertionError(_build.failure)
    assert _build.executable is not None
    return _build.executable


# ---------------------------------------------------------------------------------------------
# The fixtures a scenario's Mac is made of.


def _write_program(path: Path, text: str, executable: bool = True) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding="utf-8")
    path.chmod(0o755 if executable else 0o644)


def _tool_program(runs_record: Path) -> str:
    # A tool KensaiApp needs. If anything runs it, it says so in the record (CP-8: ka-desk runs
    # none of them).
    return f"#!/bin/sh\nprintf '%s\\n' \"$0\" >> '{runs_record}'\nexit 0\n"


def snapshot(folder: Path) -> dict[str, bytes | None]:
    """Every entry under `folder`, with each file's bytes, so a later look can tell whether anything
    in it changed. A folder maps to None."""
    taken: dict[str, bytes | None] = {}
    if not folder.exists():
        return taken
    for path in sorted(folder.rglob("*")):
        relative = str(path.relative_to(folder))
        taken[relative] = None if path.is_dir() else path.read_bytes()
    return taken


@dataclass
class Running:
    process: subprocess.Popen[str]
    address: str
    errors: list[str]


@dataclass
class Desk:
    """One scenario's Mac, the ka-desk running on it, and the page it serves."""

    scratch: Path
    login_shell_mode: str = "answers"  # answers | fails | never-exits
    reduced_motion: bool = False
    viewport_width: int | None = None
    font_hosts: str = "open"  # open | refusing | unanswered
    running: Running | None = None
    playwright: Playwright | None = None
    browser: Browser | None = None
    page: Page | None = None
    requests: list[str] = field(default_factory=list)
    dialogs: list[str] = field(default_factory=list)
    titles: dict[str, str] = field(default_factory=dict)
    settings_path: Path | None = None
    settings_bytes: bytes | None = None
    set_aside_paths: list[Path] = field(default_factory=list)
    folder_snapshots: dict[str, dict[str, bytes | None]] = field(default_factory=dict)
    read_only: list[Path] = field(default_factory=list)
    removal_choice: str | None = None

    # --- the places

    @property
    def home(self) -> Path:
        return self.scratch / "home"

    @property
    def login_path_folder(self) -> Path:
        return self.scratch / "mac" / "login-path"

    @property
    def start_path_folder(self) -> Path:
        return self.scratch / "mac" / "start-path"

    @property
    def login_shell(self) -> Path:
        return self.scratch / "mac" / "login-shell"

    @property
    def shell_runs(self) -> Path:
        return self.scratch / "records" / "login-shell-runs"

    @property
    def tool_runs(self) -> Path:
        return self.scratch / "records" / "tool-runs"

    @property
    def folder_choice(self) -> Path:
        return self.scratch / "records" / "folder-choice"

    @property
    def help_record(self) -> Path:
        return self.scratch / "records" / "help"

    @property
    def folders(self) -> Path:
        return self.scratch / "folders"

    def folder(self, name: str) -> Path:
        return self.folders / name

    @property
    def settings_base(self) -> Path:
        return self.home / "Library" / "Application Support"

    # --- the tools

    def put_tools(self, where: Path, names: Iterable[str]) -> None:
        where.mkdir(parents=True, exist_ok=True)
        self.tool_runs.parent.mkdir(parents=True, exist_ok=True)
        for name in names:
            _write_program(where / TOOL_PROGRAMS[name], _tool_program(self.tool_runs))

    def put_tool_not_executable(self, where: Path, name: str) -> None:
        _write_program(where / TOOL_PROGRAMS[name], _tool_program(self.tool_runs), executable=False)

    def tools_run(self) -> list[str]:
        if not self.tool_runs.exists():
            return []
        return self.tool_runs.read_text(encoding="utf-8").splitlines()

    def login_shell_runs(self) -> int:
        if not self.shell_runs.exists():
            return 0
        return len(self.shell_runs.read_text(encoding="utf-8").splitlines())

    def _write_login_shell(self) -> None:
        if self.login_shell_mode == "fails":
            before = "echo 'the shell files failed' >&2\nexit 1\n"
        elif self.login_shell_mode == "never-exits":
            before = "exec /bin/sleep 86400\n"
        else:
            before = ""
        self.shell_runs.parent.mkdir(parents=True, exist_ok=True)
        _write_program(
            self.login_shell,
            "#!/bin/sh\n"
            "# Stands for the owner's login shell.\n"
            "# Its shell files print noise and export a token.\n"
            f"printf '%s\\n' \"$*\" >> '{self.shell_runs}'\n"
            "echo 'Noise the shell files print before the command'\n"
            f"KA_DESK_SCENARIO_TOKEN='{SHELL_TOKEN}'; export KA_DESK_SCENARIO_TOKEN\n"
            f"echo 'KA_DESK_SCENARIO_TOKEN={SHELL_TOKEN}'\n"
            f"{before}"
            f"PATH='{self.login_path_folder}'; export PATH\n"
            'command=""; take=0\n'
            'for argument in "$@"; do\n'
            '  if [ "$take" = 1 ]; then command="$argument"; take=0; continue; fi\n'
            '  case "$argument" in --*) ;; -*c*) take=1 ;; esac\n'
            "done\n"
            'if [ -n "$command" ]; then /bin/sh -c "$command"; else /bin/sh; fi\n'
            "status=$?\n"
            "echo 'Noise the shell files print after the command'\n"
            "exit $status\n",
        )

    # --- the instances and cores the owner can choose

    def make_core(self, folder: Path, entries: Iterable[str] = CORE_ENTRIES) -> None:
        folder.mkdir(parents=True, exist_ok=True)
        for entry in entries:
            path = folder / entry
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text("# a KensaiApp core entry, for a scenario\n", encoding="utf-8")

    def write_env(self, instance: Path, text: str) -> None:
        instance.mkdir(parents=True, exist_ok=True)
        (instance / ".env").write_text(
            text.replace("{folders}", str(self.folders)), encoding="utf-8"
        )

    def take_snapshot(self, name: str) -> None:
        self.folder_snapshots[name] = snapshot(self.folder(name))

    # --- the folder chooser and the help service

    def answer_chooser_with(self, folder: Path | None) -> None:
        self.folder_choice.parent.mkdir(parents=True, exist_ok=True)
        self.folder_choice.write_text("" if folder is None else f"{folder}\n", encoding="utf-8")

    def help_addresses(self) -> list[str]:
        if not self.help_record.exists():
            return []
        return [line for line in self.help_record.read_text(encoding="utf-8").splitlines() if line]

    # --- the settings file

    def settings_files(self) -> list[Path]:
        if not self.settings_base.exists():
            return []
        return sorted(path for path in self.settings_base.rglob("*") if path.is_file())

    def the_settings_file(self) -> Path:
        files = self.settings_files()
        assert len(files) == 1, (
            f"ka-desk keeps exactly one settings file under {self.settings_base}, "
            f"and these files are there: {files}"
        )
        return files[0]

    def make_read_only(self, folder: Path) -> None:
        folder.chmod(stat.S_IRUSR | stat.S_IXUSR | stat.S_IRGRP | stat.S_IXGRP)
        self.read_only.append(folder)

    # --- ka-desk itself

    def open(self) -> Page:
        """Start the test build and open its page in a fresh browser page."""
        executable = test_build()
        self._write_login_shell()
        self.start_path_folder.mkdir(parents=True, exist_ok=True)
        self.login_path_folder.mkdir(parents=True, exist_ok=True)
        self.home.mkdir(parents=True, exist_ok=True)
        (self.scratch / "tmp").mkdir(parents=True, exist_ok=True)
        environment = {
            "HOME": str(self.home),
            "PATH": str(self.start_path_folder),
            "TMPDIR": str(self.scratch / "tmp"),
            "LANG": "en_US.UTF-8",
            "KA_DESK_TEST_LOGIN_SHELL": str(self.login_shell),
            "KA_DESK_TEST_FOLDER_CHOICE": str(self.folder_choice),
            "KA_DESK_TEST_HELP_RECORD": str(self.help_record),
        }
        process = subprocess.Popen(
            [str(executable)],
            cwd=self.scratch,
            env=environment,
            stdin=subprocess.DEVNULL,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
            start_new_session=True,
        )
        assert process.stdout is not None
        assert process.stderr is not None
        output: queue.Queue[str] = queue.Queue()
        errors: list[str] = []
        threading.Thread(target=_read_into, args=(process.stdout, output), daemon=True).start()
        threading.Thread(target=_collect_into, args=(process.stderr, errors), daemon=True).start()
        address = _wait_for_address(process, output, errors)
        self.running = Running(process, address, errors)
        if address is None:
            self.quit()
            raise AssertionError(
                f"The test build printed no line beginning {BRIDGE_LINE_START!r} within "
                f"{ADDRESS_TIMEOUT_SECONDS} seconds. It wrote on standard error: {errors[-20:]!r}"
            )
        self.page = self._new_page()
        self.page.goto(address)
        return self.page

    def quit(self) -> None:
        """Quit ka-desk and close its page."""
        if self.page is not None:
            try:
                self.page.context.close()
            except Error:
                pass
            self.page = None
        if self.running is not None:
            _stop(self.running.process)
            self.running = None

    def _new_page(self) -> Page:
        if self.browser is None:
            try:
                self.playwright = sync_playwright().start()
            except Exception as error:
                if any(sign in str(error) for sign in MISSING_LIBRARIES_SIGNS):
                    raise LibrariesMissing(LIBRARIES_MISSING) from error
                raise
            try:
                self.browser = self.playwright.chromium.launch(headless=True)
            except Error as error:
                if MISSING_BROWSER_SIGN in str(error):
                    raise ChromiumMissing(CHROMIUM_MISSING) from error
                if any(sign in str(error) for sign in MISSING_LIBRARIES_SIGNS):
                    raise LibrariesMissing(LIBRARIES_MISSING) from error
                raise
        options: dict[str, Any] = {}
        if self.reduced_motion:
            options["reduced_motion"] = "reduce"
        if self.viewport_width is not None:
            options["viewport"] = {"width": self.viewport_width, "height": 800}
        context = self.browser.new_context(**options)
        if self.font_hosts != "open":
            for host in FONT_HOSTS:
                context.route(f"https://{host}/**", self._font_route)
        page = context.new_page()
        page.on("request", self._note_request)
        page.on("dialog", self._note_dialog)
        return page

    def _font_route(self, route: Route) -> None:
        if self.font_hosts == "refusing":
            route.abort()
        # Unanswered: the request is left pending, as a host that never answers leaves it.

    def _note_request(self, request: Request) -> None:
        self.requests.append(request.url)

    def _note_dialog(self, dialog: Any) -> None:
        self.dialogs.append(dialog.message)
        dialog.dismiss()

    def clean_up(self) -> None:
        self.quit()
        if self.browser is not None:
            try:
                self.browser.close()
            except Error:
                pass
        if self.playwright is not None:
            self.playwright.stop()
        for folder in self.read_only:
            if folder.exists():
                folder.chmod(0o755)
        shutil.rmtree(self.scratch, ignore_errors=True)


def new_desk() -> Desk:
    # Resolved, so a path ka-desk shows is the one the scenario made, with no symbolic link in it.
    return Desk(scratch=Path(tempfile.mkdtemp(prefix="ka-desk-scenario-")).resolve())


def _read_into(stream: Iterable[str], lines: queue.Queue[str]) -> None:
    for line in stream:
        lines.put(line.rstrip("\n"))
    lines.put(END_OF_OUTPUT)


def _collect_into(stream: Iterable[str], lines: list[str]) -> None:
    for line in stream:
        lines.append(line.rstrip("\n"))


def _wait_for_address(
    process: subprocess.Popen[str], output: queue.Queue[str], errors: list[str]
) -> str | None:
    import time

    deadline = time.monotonic() + ADDRESS_TIMEOUT_SECONDS
    while time.monotonic() < deadline:
        try:
            line = output.get(timeout=max(0.1, deadline - time.monotonic()))
        except queue.Empty:
            return None
        if line == END_OF_OUTPUT and process.poll() is not None:
            return None
        if line.startswith(BRIDGE_LINE_START):
            address = line[len(BRIDGE_LINE_START) :].strip()
            if re.match(r"^https?://(127\.0\.0\.1|localhost|\[::1\])(:\d+)?(/|$)", address):
                return address
            raise AssertionError(
                f"The test build's page is not on the loopback address: {address!r}"
            )
    return None


def _stop(process: subprocess.Popen[str]) -> None:
    if process.poll() is None:
        try:
            os.killpg(process.pid, signal.SIGTERM)
        except ProcessLookupError:
            pass
        try:
            process.wait(timeout=STOP_TIMEOUT_SECONDS)
        except subprocess.TimeoutExpired:
            os.killpg(process.pid, signal.SIGKILL)
            process.wait()
    # Whatever the program started in its own group, such as a login shell that never exits.
    try:
        os.killpg(process.pid, signal.SIGKILL)
    except (ProcessLookupError, PermissionError):
        pass

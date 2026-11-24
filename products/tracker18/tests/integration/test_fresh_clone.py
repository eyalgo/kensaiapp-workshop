"""Integration test of the README's fresh-copy commands, typed in a clone of the product's files.

Checks SRS FR-4 (the written setup instructions take a reader from a fresh copy to the tracker in
their browser) and C-7 (the tracker needs nothing a reader has not been told to install). Each
check here is a function over plain values, so a case can hand it constructed input and see it
fail for the one reason it exists.
"""

from __future__ import annotations

import http.client
import os
import queue
import re
import shutil
import signal
import socket
import subprocess
import sys
import tempfile
import threading
import time
from dataclasses import dataclass
from pathlib import Path
from typing import IO

import pytest
from test_start import PRODUCT_ROOT, PUBLIC_ADDRESS, READY_LINE, fenced_blocks

import main

README = PRODUCT_ROOT / "README.md"
CLONE_LINE = f"git clone {PUBLIC_ADDRESS}"
START_LINE = "python3 main.py"
CLONED_PRODUCT = "kensaiapp-workshop/products/tracker18"
GOOD_BLOCK = [CLONE_LINE, f"cd {CLONED_PRODUCT}", START_LINE]
OPERATING_SYSTEM_DIRECTORIES = ("/usr/bin", "/bin", "/usr/sbin", "/sbin")
MINIMUM_PYTHON = (3, 11)
STOP_BOUND_SECONDS = 10
PAGE_RETRY_SECONDS = 0.1
REQUEST_TIMEOUT_SECONDS = 2
CLONE_COMMAND = "git clone"
READY_PREFIX, READY_SUFFIX = READY_LINE.format(port=main.ADDRESS[1], location="{location}").split(
    "{location}"
)
PRODUCT_DATA_END = ("products", "tracker18", "data")
PRODUCT_IN_CLONE = Path(*PRODUCT_DATA_END[:-1])
BUILT_DIRECTORY = "built"
# The commit that builds the repository would otherwise start Git's own maintenance in the
# background, which packs the new objects while the clone reads them: "unable to read tree".
GIT_QUIETLY = [
    "git",
    "-c",
    "core.hooksPath=/dev/null",
    "-c",
    "commit.gpgsign=false",
    "-c",
    "maintenance.auto=false",
]
BUILT_IDENTITY = [
    "-c",
    "user.name=fresh-clone-test",
    "-c",
    "user.email=fresh-clone-test@example.invalid",
]
FIRST_RUN_SENTENCE = "There are no projects yet."
CREATE_FORM = 'action="/projects"'
PROJECT_LINK = re.compile(r'href="/projects/\d+"')
FIRST_RUN_PAGE = (
    '<p class="empty">There are no projects yet. Type a name for your first project and press '
    'Create.</p><form method="post" action="/projects"><input name="name"></form>'
)


def clone_blocks(readme: str) -> list[list[str]]:
    """Every fenced block of the README whose first line begins `git clone`."""
    return [
        block for block in fenced_blocks(readme) if block and block[0].startswith(CLONE_COMMAND)
    ]


def clone_block(readme: str) -> list[str] | None:
    """The README's fresh-copy block, or None unless exactly one block begins with a clone."""
    blocks = clone_blocks(readme)
    return blocks[0] if len(blocks) == 1 else None


def clone_directory(clone_command: str) -> str:
    """The directory `git clone` makes for the command's address.

    Its last path segment, less `.git`.
    """
    return clone_command.split()[-1].rstrip("/").rsplit("/", 1)[-1].removesuffix(".git")


def part_three_findings(readme: str) -> list[str]:
    """Every way the README's fresh-copy block is not the three commands a reader types.

    The block is the README's only fenced block whose first line begins `git clone`. It is exactly
    three commands, one to a line: the clone of the public address, a move into the tracker's
    directory, and the start. None of them names uv.
    """
    blocks = clone_blocks(readme)
    if len(blocks) != 1:
        return [f"{len(blocks)} blocks begin with {CLONE_COMMAND}, and exactly one must"]
    commands = [line.strip() for line in blocks[0] if line.strip()]
    findings = []
    if len(commands) != len(GOOD_BLOCK):
        findings.append(f"the block holds {len(commands)} commands, and must hold three")
    if commands[0] != f"{CLONE_COMMAND} {PUBLIC_ADDRESS}":
        findings.append("the first command is not a clone of the public address")
    if commands[-1] != START_LINE:
        findings.append(f"the last command is not {START_LINE}")
    for command in commands:
        if "&&" in command or ";" in command:
            findings.append(f"{command!r} joins commands on one line")
        if re.search(r"\buv\b", command):
            findings.append(f"{command!r} names uv")
    return findings


def address_finding(port: int) -> str | None:
    """A finding when anything answers at the loopback address.

    Only a refused connection is free.
    """
    address = f"http://127.0.0.1:{port}"
    try:
        socket.create_connection(("127.0.0.1", port), timeout=2).close()
    except ConnectionRefusedError:
        return None
    except OSError as error:
        return f"Something already answers at {address}: {error}."
    return f"Something already answers at {address}, so nothing was run."


def interpreter_finding(version: tuple[int, int]) -> str | None:
    """A finding when the interpreter the commands would get is older than Python 3.11."""
    if version < MINIMUM_PYTHON:
        return "No Python 3.11 or later was found, so the README's commands cannot run."
    return None


def commands_environment(scratch: Path, interpreter: Path) -> dict[str, str]:
    """The environment the README's commands run under, built from nothing inside the scratch.

    It holds `HOME`, an empty directory of the scratch's own, and `PATH`: first a `bin` directory
    of the scratch holding one `python3`, a link to the interpreter, and so no uv; then those of
    the operating system's own command directories that exist.
    """
    home = scratch / "home"
    home.mkdir()
    binaries = scratch / "bin"
    binaries.mkdir()
    (binaries / "python3").symlink_to(interpreter.resolve())
    system = [directory for directory in OPERATING_SYSTEM_DIRECTORIES if Path(directory).is_dir()]
    return {"HOME": str(home), "PATH": ":".join([str(binaries), *system])}


def first_line_findings(line: str, clone: Path) -> list[str]:
    """Every way the tracker's first line is not the start line for a location inside the clone.

    Paths are compared resolved, because macOS prints the resolved form of a scratch directory.
    """
    if not (line.startswith(READY_PREFIX) and line.endswith(READY_SUFFIX)):
        return [f"the first line is not the start line: {line!r}"]
    location = Path(line[len(READY_PREFIX) : -len(READY_SUFFIX)]).resolve()
    findings = []
    if not location.is_relative_to(clone.resolve()):
        findings.append(f"the first line's saved data location {location} is outside the clone")
    if location.parts[-len(PRODUCT_DATA_END) :] != PRODUCT_DATA_END:
        findings.append(
            f"the first line's saved data location {location} does not end in {PRODUCT_DATA_END}"
        )
    return findings


def page_findings(status: int, body: str) -> list[str]:
    """Every way a response is not the Projects page in its first-run state."""
    findings = []
    if status != 200:
        findings.append(f"the status is {status}, not 200")
    if PROJECT_LINK.search(body):
        findings.append("the page lists a project")
    if FIRST_RUN_SENTENCE not in body:
        findings.append(f"the page lacks the sentence beginning {FIRST_RUN_SENTENCE!r}")
    if CREATE_FORM not in body:
        findings.append("the page lacks the form that creates a project")
    return findings


@dataclass(frozen=True)
class FreshCloneRun:
    """What a run of the README's commands in a fresh clone found, and what it made."""

    findings: list[str]
    scratch: Path | None
    group: int | None


def _clone(source: Path, scratch: Path, clone_name: str) -> Path:
    """A clone of a repository built in the scratch from the product's files as they stand on disk.

    `source` is the product directory. The files the repository that holds it lists are copied to
    `products/tracker18/` of a folder of the run's own, so an edit is copied as it is on disk and a
    file ignored by Git is never copied. That folder is made a Git repository, and its clone is
    returned. Nothing is written into the repository that holds the product.
    """
    listing = subprocess.run(
        ["git", "-C", str(source), "ls-files", "-z"], capture_output=True, check=True
    ).stdout.decode()
    built = scratch / BUILT_DIRECTORY
    for name in filter(None, listing.split("\0")):
        # A deletion that is not staged leaves the file in the index, so the listing alone would
        # copy a file the disk no longer holds.
        if not ((source / name).is_symlink() or (source / name).is_file()):
            continue
        target = built / PRODUCT_IN_CLONE / name
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(source / name, target, follow_symlinks=False)
    subprocess.run([*GIT_QUIETLY, "init", "--quiet", str(built)], check=True)
    subprocess.run([*GIT_QUIETLY, "-C", str(built), "add", "--force", "--all"], check=True)
    commit = [*GIT_QUIETLY, *BUILT_IDENTITY, "-C", str(built), "commit", "--quiet", "-m", "built"]
    subprocess.run(commit, check=True)
    clone = scratch / clone_name
    subprocess.run([*GIT_QUIETLY, "clone", "--quiet", str(built), str(clone)], check=True)
    return clone


def _lines_onto(stream: IO[str], lines: queue.Queue[str | None]) -> None:
    for line in stream:
        lines.put(line.rstrip("\n"))
    lines.put(None)


def _answer(port: int, timeout: float) -> tuple[int, str] | None:
    """The status and body `GET /` gets at the loopback port, or None when nothing answers."""
    connection = http.client.HTTPConnection("127.0.0.1", port, timeout=timeout)
    try:
        connection.request("GET", "/")
        response = connection.getresponse()
        return response.status, response.read().decode("utf-8", errors="replace")
    except OSError:
        return None
    finally:
        connection.close()


def _stop(process: subprocess.Popen[str]) -> None:
    """Stop the process group the commands ran in: a polite stop, then a forced one."""
    group = process.pid
    try:
        os.killpg(group, signal.SIGINT)
        process.wait(timeout=STOP_BOUND_SECONDS)
    except (ProcessLookupError, subprocess.TimeoutExpired):
        pass
    try:
        os.killpg(group, signal.SIGKILL)
    except ProcessLookupError:
        return
    process.wait()
    gone_by = time.monotonic() + STOP_BOUND_SECONDS
    while time.monotonic() < gone_by:
        try:
            os.killpg(group, 0)
        except ProcessLookupError:
            return
        time.sleep(PAGE_RETRY_SECONDS)


def _await_tracker(
    process: subprocess.Popen[str],
    lines: queue.Queue[str | None],
    clone: Path,
    port: int,
    deadline: float,
    deadline_seconds: float,
) -> list[str]:
    """Await the first line, then the first-run page, until the deadline.

    It returns the findings if either fails.
    """
    try:
        line = lines.get(timeout=max(deadline - time.monotonic(), 0))
    except queue.Empty:
        return [f"the tracker printed no first line within {deadline_seconds} seconds"]
    if line is None:
        return ["the tracker ended before it printed a first line"]
    findings = first_line_findings(line, clone)
    if findings:
        return findings
    while (remaining := deadline - time.monotonic()) > 0:
        if process.poll() is not None:
            return ["the tracker is not still running"]
        answer = _answer(port, min(REQUEST_TIMEOUT_SECONDS, remaining))
        if answer is not None and answer[0] == 200:
            if process.poll() is not None:
                return ["the tracker is not still running"]
            return page_findings(*answer)
        time.sleep(PAGE_RETRY_SECONDS)
    return [f"the first-run page did not answer 200 within {deadline_seconds} seconds"]


def run_fresh_clone(
    commands: list[str], *, source: Path, clone_name: str, port: int, deadline_seconds: float
) -> FreshCloneRun:
    """Type the README's remaining commands in a fresh clone, and stop and remove what that made.

    The address is checked first and a finding ends the run before anything is made. One deadline
    starts as the clone starts. The commands run word for word as one `/bin/sh` script in a session
    of their own, from the scratch directory, with standard input at end-of-file. Whatever the
    outcome, the tracker's process group is stopped, nothing is left answering at the address, and
    the scratch directory is removed from outside.
    """
    findings = [
        found
        for found in (address_finding(port), interpreter_finding(sys.version_info[:2]))
        if found
    ]
    if findings:
        return FreshCloneRun(findings, scratch=None, group=None)
    scratch = Path(tempfile.mkdtemp()).resolve()
    process: subprocess.Popen[str] | None = None
    reader: threading.Thread | None = None
    try:
        deadline = time.monotonic() + deadline_seconds
        clone = _clone(source, scratch, clone_name)
        interpreter = Path(getattr(sys, "_base_executable", sys.executable))
        process = subprocess.Popen(
            ["/bin/sh", "-c", "\n".join(commands)],
            cwd=scratch,
            env=commands_environment(scratch, interpreter),
            stdin=subprocess.DEVNULL,
            stdout=subprocess.PIPE,
            stderr=subprocess.DEVNULL,
            text=True,
            start_new_session=True,
        )
        lines: queue.Queue[str | None] = queue.Queue()
        reader = threading.Thread(target=_lines_onto, args=(process.stdout, lines), daemon=True)
        reader.start()
        findings = _await_tracker(process, lines, clone, port, deadline, deadline_seconds)
    finally:
        if process is not None:
            _stop(process)
        if reader is not None:
            reader.join(timeout=STOP_BOUND_SECONDS)
        still_answering = address_finding(port) is not None
        shutil.rmtree(scratch)
    if still_answering:
        findings.append(f"after the stop, something still answers at http://127.0.0.1:{port}")
    return FreshCloneRun(findings, scratch, group=process.pid)


def _readme_with(*blocks: list[str]) -> str:
    return "## Making a copy\n\n" + "".join("```\n" + "\n".join(b) + "\n```\n\n" for b in blocks)


def _free_port() -> int:
    with socket.socket() as probe:
        probe.bind(("127.0.0.1", 0))
        return int(probe.getsockname()[1])


def test_the_part_three_check_gives_no_finding_on_the_real_readme() -> None:
    assert part_three_findings(README.read_text(encoding="utf-8")) == []
    assert part_three_findings(_readme_with(GOOD_BLOCK)) == []


def test_the_part_three_check_refuses_a_fourth_command() -> None:
    assert part_three_findings(_readme_with([*GOOD_BLOCK[:2], "ls", START_LINE]))
    assert part_three_findings(_readme_with(GOOD_BLOCK[:1] + GOOD_BLOCK[2:]))


def test_the_part_three_check_refuses_a_first_command_that_is_not_the_public_clone() -> None:
    other = ["git clone https://example.com/elsewhere", *GOOD_BLOCK[1:]]
    suffixed = [CLONE_LINE + ".git", *GOOD_BLOCK[1:]]
    assert part_three_findings(_readme_with(other))
    assert part_three_findings(_readme_with(suffixed))


def test_the_part_three_check_refuses_a_last_command_that_is_not_the_start() -> None:
    assert part_three_findings(_readme_with([*GOOD_BLOCK[:2], "python3 main.py --reload"]))


def test_the_part_three_check_refuses_commands_joined_on_one_line() -> None:
    joined = [CLONE_LINE, f"cd {CLONED_PRODUCT} && {START_LINE}", START_LINE]
    semicolon = [CLONE_LINE, f"cd {CLONED_PRODUCT}; {START_LINE}", START_LINE]
    assert part_three_findings(_readme_with(joined))
    assert part_three_findings(_readme_with(semicolon))


def test_the_part_three_check_refuses_a_command_that_names_uv() -> None:
    assert part_three_findings(_readme_with([*GOOD_BLOCK[:2], "uv run python3 main.py"]))


def test_the_part_three_check_refuses_two_blocks_that_begin_with_a_clone() -> None:
    assert part_three_findings(_readme_with(GOOD_BLOCK, GOOD_BLOCK))
    assert part_three_findings(_readme_with(GOOD_BLOCK, ["cd products/tracker18"])) == []


def test_the_address_check_reports_an_address_something_already_answers() -> None:
    with socket.socket() as held:
        held.bind(("127.0.0.1", 0))
        held.listen()
        finding = address_finding(held.getsockname()[1])
    assert finding is not None
    assert "already answers" in finding


def test_the_address_check_reports_nothing_on_a_free_port() -> None:
    assert address_finding(_free_port()) is None


def test_the_interpreter_check_refuses_python_3_9() -> None:
    finding = interpreter_finding((3, 9))
    assert finding is not None
    assert "no python 3.11 or later was found" in finding.lower()
    assert interpreter_finding((3, 11)) is None
    assert interpreter_finding((3, 14)) is None


def test_the_environment_the_commands_get_is_built_from_nothing(tmp_path: Path) -> None:
    interpreter = Path(getattr(sys, "_base_executable", sys.executable))
    environment = commands_environment(tmp_path, interpreter)
    assert set(environment) == {"HOME", "PATH"}
    assert Path(environment["HOME"]).is_dir()
    assert list(Path(environment["HOME"]).iterdir()) == []
    first, *later = environment["PATH"].split(":")
    assert [path.name for path in Path(first).iterdir()] == ["python3"]
    assert (Path(first) / "python3").resolve() == interpreter.resolve()
    assert not (Path(first) / "uv").exists()
    assert set(later) <= set(OPERATING_SYSTEM_DIRECTORIES)
    assert all(Path(directory).is_dir() for directory in later)
    assert "VIRTUAL_ENV" not in environment and "PYTHONPATH" not in environment


def test_the_first_line_check_refuses_a_location_outside_the_clone(tmp_path: Path) -> None:
    clone = tmp_path / "kensaiapp-workshop"
    inside = clone / "products" / "tracker18" / "data"
    outside = tmp_path / "elsewhere" / "products" / "tracker18" / "data"
    wrong_end = clone / "data"
    line = READY_LINE.format(port=8018, location="{}")
    assert first_line_findings(line.format(inside), clone) == []
    assert first_line_findings(line.format(outside), clone)
    assert first_line_findings(line.format(wrong_end), clone)
    assert first_line_findings("The tracker didn't start.", clone)
    clone.mkdir()
    alias = tmp_path / "alias"
    alias.symlink_to(tmp_path)
    assert first_line_findings(line.format(inside), alias / clone.name) == []


def test_the_page_check_refuses_a_page_that_is_not_the_first_run_page() -> None:
    listing = FIRST_RUN_PAGE + '<a href="/projects/3">Alpha</a>'
    no_sentence = FIRST_RUN_PAGE.replace("There are no projects yet.", "Welcome.")
    no_form = FIRST_RUN_PAGE.replace('action="/projects"', 'action="/other"')
    assert page_findings(200, FIRST_RUN_PAGE) == []
    assert any("lists a project" in found for found in page_findings(200, listing))
    assert any("sentence" in found for found in page_findings(200, no_sentence))
    assert any("form" in found for found in page_findings(200, no_form))
    assert any("200" in found for found in page_findings(503, FIRST_RUN_PAGE))


README_DEADLINE_SECONDS = 600
STAND_IN_DEADLINE_SECONDS = 30
STAND_IN_COMMANDS = [f"cd {CLONED_PRODUCT}", START_LINE]
CLONE_DIRECTORY = "kensaiapp-workshop"
STAND_IN_TRACKER = PRODUCT_IN_CLONE
STAND_IN_IDENTITY = ["-c", "user.name=stand-in", "-c", "user.email=stand-in@example.invalid"]
_STAND_IN_HEAD = (
    "import time\nfrom pathlib import Path\n"
    f"LINE = {READY_PREFIX!r} + str(Path(__file__).resolve().parent / 'data') + {READY_SUFFIX!r}\n"
)
OUTSIDE_LINE = f"{READY_PREFIX}/nowhere/products/tracker18/data{READY_SUFFIX}"


def _stand_in_repository(
    tmp_path: Path, files: dict[str, str], outside: dict[str, str] | None = None
) -> Path:
    """A committed Git repository: `files` in its tracker directory, `outside` beside the product.

    Both name their files by path relative to where they go: the tracker directory for `files`, the
    repository's top level for `outside`. The repository is returned by its top level.
    """
    source = tmp_path / "source"
    placed = {STAND_IN_TRACKER / name: text for name, text in files.items()}
    placed |= {Path(name): text for name, text in (outside or {}).items()}
    for path, text in placed.items():
        (source / path).parent.mkdir(parents=True, exist_ok=True)
        (source / path).write_text(text, encoding="utf-8")
    subprocess.run([*GIT_QUIETLY, "init", "--quiet", str(source)], check=True)
    subprocess.run([*GIT_QUIETLY, "-C", str(source), "add", "."], check=True)
    commit = [*GIT_QUIETLY, *STAND_IN_IDENTITY, "-C", str(source), "commit", "--quiet", "-m", "x"]
    subprocess.run(commit, check=True)
    return source


def _stand_in_source(tmp_path: Path, program: str) -> Path:
    """A Git repository whose tracker directory holds a stand-in `main.py`, committed."""
    return _stand_in_repository(tmp_path, {"main.py": _STAND_IN_HEAD + program})


def _stand_in_run(tmp_path: Path, program: str) -> FreshCloneRun:
    return run_fresh_clone(
        STAND_IN_COMMANDS,
        source=_stand_in_source(tmp_path, program) / STAND_IN_TRACKER,
        clone_name=CLONE_DIRECTORY,
        port=_free_port(),
        deadline_seconds=STAND_IN_DEADLINE_SECONDS,
    )


def _nothing_of_the_run_is_left(run: FreshCloneRun) -> bool:
    if run.group is None or run.scratch is None:
        return True
    try:
        os.killpg(run.group, 0)
    except ProcessLookupError:
        return not run.scratch.exists()
    return False


def test_the_readmes_fresh_copy_commands_start_the_tracker_from_a_fresh_clone() -> None:
    readme = README.read_text(encoding="utf-8")
    assert part_three_findings(readme) == []
    block = clone_block(readme)
    assert block is not None
    port = main.ADDRESS[1]

    run = run_fresh_clone(
        block[1:],
        source=PRODUCT_ROOT,
        clone_name=clone_directory(block[0]),
        port=port,
        deadline_seconds=README_DEADLINE_SECONDS,
    )

    assert run.findings == []
    assert _nothing_of_the_run_is_left(run)
    assert address_finding(port) is None


def test_a_tracker_that_ends_after_its_line_fails_the_run(tmp_path: Path) -> None:
    run = _stand_in_run(tmp_path, "print(LINE, flush=True)\n")
    assert any("not still running" in finding for finding in run.findings)
    assert _nothing_of_the_run_is_left(run)


def test_a_run_that_prints_nothing_fails_at_its_deadline(tmp_path: Path) -> None:
    started = time.monotonic()
    run = _stand_in_run(tmp_path, "time.sleep(60)\n")
    elapsed = time.monotonic() - started
    assert any("printed no first line" in finding for finding in run.findings)
    assert elapsed < STAND_IN_DEADLINE_SECONDS + STOP_BOUND_SECONDS + 5
    assert _nothing_of_the_run_is_left(run)


def test_a_first_line_printed_after_ten_seconds_is_inside_the_deadline(tmp_path: Path) -> None:
    run = _stand_in_run(tmp_path, "time.sleep(10)\nprint(LINE, flush=True)\ntime.sleep(60)\n")
    assert not any("printed no first line" in finding for finding in run.findings)
    assert any("page" in finding for finding in run.findings)
    assert _nothing_of_the_run_is_left(run)


def test_a_run_that_answers_with_a_wrong_first_line_fails_the_run(tmp_path: Path) -> None:
    run = _stand_in_run(tmp_path, f"print({OUTSIDE_LINE!r}, flush=True)\ntime.sleep(60)\n")
    assert any(
        "first line" in finding and "outside the clone" in finding for finding in run.findings
    )
    assert _nothing_of_the_run_is_left(run)


def test_a_tracker_that_is_still_running_when_the_run_fails_is_stopped(tmp_path: Path) -> None:
    run = _stand_in_run(tmp_path, "print(LINE, flush=True)\ntime.sleep(60)\n")
    assert any("page" in finding for finding in run.findings)
    assert _nothing_of_the_run_is_left(run)


def _scratches_in(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> Path:
    """A directory of the case's own where every scratch the run makes lands, so the case can see
    whether one was left behind."""
    scratches = tmp_path / "scratches"
    scratches.mkdir()
    monkeypatch.setattr(tempfile, "tempdir", str(scratches))
    return scratches


def test_a_run_with_something_at_the_address_runs_nothing(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    scratches = _scratches_in(tmp_path, monkeypatch)
    with socket.socket() as held:
        held.bind(("127.0.0.1", 0))
        held.listen()
        run = run_fresh_clone(
            STAND_IN_COMMANDS,
            source=tmp_path / "never-read",
            clone_name=CLONE_DIRECTORY,
            port=held.getsockname()[1],
            deadline_seconds=STAND_IN_DEADLINE_SECONDS,
        )
    assert any("already answers" in finding for finding in run.findings)
    assert run.scratch is None and run.group is None
    assert list(scratches.iterdir()) == []


def test_a_run_whose_clone_fails_leaves_no_scratch_behind(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    scratches = _scratches_in(tmp_path, monkeypatch)
    not_a_repository = tmp_path / "plain"
    not_a_repository.mkdir()
    monkeypatch.setenv("GIT_CEILING_DIRECTORIES", str(tmp_path))
    try:
        run: FreshCloneRun | None = run_fresh_clone(
            STAND_IN_COMMANDS,
            source=not_a_repository,
            clone_name=CLONE_DIRECTORY,
            port=_free_port(),
            deadline_seconds=STAND_IN_DEADLINE_SECONDS,
        )
    except subprocess.CalledProcessError:
        run = None
    assert run is None or run.findings
    assert list(scratches.iterdir()) == []


def test_a_run_that_built_and_cloned_leaves_nothing_it_made_behind(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    source = _stand_in_source(tmp_path, "print(LINE, flush=True)\n") / STAND_IN_TRACKER
    scratches = _scratches_in(tmp_path, monkeypatch)

    run = run_fresh_clone(
        STAND_IN_COMMANDS,
        source=source,
        clone_name=CLONE_DIRECTORY,
        port=_free_port(),
        deadline_seconds=STAND_IN_DEADLINE_SECONDS,
    )

    assert any("not still running" in finding for finding in run.findings)
    assert list(scratches.iterdir()) == []


def test_a_page_that_never_answers_does_not_hold_the_run_past_its_deadline(
    tmp_path: Path,
) -> None:
    clone = tmp_path / CLONE_DIRECTORY
    lines: queue.Queue[str | None] = queue.Queue()
    lines.put(READY_PREFIX + str(clone / "products" / "tracker18" / "data") + READY_SUFFIX)
    running = subprocess.Popen([sys.executable, "-c", "import time; time.sleep(60)"], text=True)
    deadline_seconds = 0.5
    try:
        with socket.socket() as silent:
            silent.bind(("127.0.0.1", 0))
            silent.listen()
            started = time.monotonic()
            findings = _await_tracker(
                running,
                lines,
                clone,
                silent.getsockname()[1],
                started + deadline_seconds,
                deadline_seconds,
            )
            elapsed = time.monotonic() - started
    finally:
        running.kill()
        running.wait()
    assert any("page" in finding for finding in findings)
    assert elapsed < deadline_seconds + 1


def _clone_of(tmp_path: Path, source: Path) -> Path:
    """The clone `_clone` makes of the stand-in repository's tracker directory, in a scratch of the
    case's own."""
    scratch = tmp_path / "scratch"
    scratch.mkdir()
    return _clone(source / STAND_IN_TRACKER, scratch, CLONE_DIRECTORY)


def _repository_state(source: Path) -> list[str]:
    """What a run could change in the repository: its status, its index entries and its refs."""
    return [
        subprocess.run(
            ["git", "-C", str(source), *arguments], capture_output=True, text=True, check=True
        ).stdout
        for arguments in (["status", "--porcelain"], ["ls-files", "--stage"], ["show-ref"])
    ]


def test_an_ignored_file_on_disk_is_absent_from_the_clone(tmp_path: Path) -> None:
    source = _stand_in_repository(tmp_path, {"main.py": "kept", ".gitignore": "data/\n"})
    saved = source / STAND_IN_TRACKER / "data" / "saved.json"
    saved.parent.mkdir()
    saved.write_text("{}", encoding="utf-8")

    clone = _clone_of(tmp_path, source)

    assert (clone / STAND_IN_TRACKER / "main.py").read_text(encoding="utf-8") == "kept"
    assert not (clone / STAND_IN_TRACKER / "data").exists()


def test_a_clone_changes_nothing_in_the_repository_that_holds_the_product(tmp_path: Path) -> None:
    source = _stand_in_repository(
        tmp_path, {"main.py": "committed", "gone.py": "gone", ".gitignore": "data/\n"}
    )
    tracker = source / STAND_IN_TRACKER
    (tracker / "main.py").write_text("edited on disk", encoding="utf-8")
    (tracker / "gone.py").unlink()
    (tracker / "data").mkdir()
    (tracker / "data" / "saved.json").write_text("{}", encoding="utf-8")
    before = _repository_state(source)

    _clone_of(tmp_path, source)

    assert " M products/tracker18/main.py" in before[0]
    assert " D products/tracker18/gone.py" in before[0]
    assert _repository_state(source) == before


@pytest.mark.parametrize(
    "staged",
    [None, "edited on disk", "staged, then edited again"],
    ids=["not staged", "staged, not committed", "staged, then edited again on disk"],
)
def test_a_tracked_file_edited_on_disk_is_in_the_clone_as_it_is_on_disk(
    tmp_path: Path, staged: str | None
) -> None:
    source = _stand_in_repository(tmp_path, {"main.py": "committed"})
    edited = source / STAND_IN_TRACKER / "main.py"
    if staged is not None:
        edited.write_text(staged, encoding="utf-8")
        subprocess.run([*GIT_QUIETLY, "-C", str(source), "add", "."], check=True)
    edited.write_text("edited on disk", encoding="utf-8")

    clone = _clone_of(tmp_path, source)

    assert (clone / STAND_IN_TRACKER / "main.py").read_text(encoding="utf-8") == "edited on disk"


@pytest.mark.parametrize("staged", [False, True], ids=["not staged", "staged"])
def test_a_tracked_file_deleted_on_disk_is_absent_from_the_clone(
    tmp_path: Path, staged: bool
) -> None:
    source = _stand_in_repository(tmp_path, {"main.py": "kept", "gone.py": "gone"})
    (source / STAND_IN_TRACKER / "gone.py").unlink()
    if staged:
        gone = str(STAND_IN_TRACKER / "gone.py")
        remove = [*GIT_QUIETLY, "-C", str(source), "rm", "--quiet", "--cached", "--", gone]
        subprocess.run(remove, check=True)

    clone = _clone_of(tmp_path, source)

    assert (clone / STAND_IN_TRACKER / "main.py").is_file()
    assert not (clone / STAND_IN_TRACKER / "gone.py").exists()


def test_the_clone_holds_only_the_product_and_its_own_git_folder(tmp_path: Path) -> None:
    source = _stand_in_repository(tmp_path, {"main.py": "kept"}, outside={"outside.txt": "outside"})

    clone = _clone_of(tmp_path, source)

    assert sorted(path.name for path in clone.iterdir()) == [".git", "products"]
    assert [path.name for path in (clone / "products").iterdir()] == ["tracker18"]

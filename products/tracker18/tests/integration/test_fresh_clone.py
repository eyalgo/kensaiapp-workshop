"""Integration test of the README's fresh-copy commands, typed in a fresh clone of the repository.

Checks SRS FR-4 (the written setup instructions take a reader from a fresh copy to the tracker in
their browser) and C-7 (the tracker needs nothing a reader has not been told to install). Each
check here is a function over plain values, so a case can hand it constructed input and see it
fail for the one reason it exists.
"""

from __future__ import annotations

import os
import re
import socket
import subprocess
import sys
import time
from pathlib import Path

from test_start import PRODUCT_ROOT, PUBLIC_ADDRESS, READY_LINE, fenced_blocks

import main

README = PRODUCT_ROOT / "README.md"
CLONE_LINE = f"git clone {PUBLIC_ADDRESS}"
START_LINE = "python3 main.py"
CLONED_PRODUCT = "kensaiapp-workshop/products/tracker18"
GOOD_BLOCK = [CLONE_LINE, f"cd {CLONED_PRODUCT}", START_LINE]
OPERATING_SYSTEM_DIRECTORIES = ("/usr/bin", "/bin", "/usr/sbin", "/sbin")
MINIMUM_PYTHON = (3, 11)
CLONE_COMMAND = "git clone"
READY_PREFIX, READY_SUFFIX = READY_LINE.format(port=main.ADDRESS[1], location="{location}").split(
    "{location}"
)
PRODUCT_DATA_END = ("products", "tracker18", "data")
FIRST_RUN_SENTENCE = "There are no projects yet."
CREATE_FORM = 'action="/projects"'
PROJECT_LINK = re.compile(r'href="/projects/\d+"')
FIRST_RUN_PAGE = (
    '<p class="empty">There are no projects yet. Type a name for your first project and press '
    'Create.</p><form method="post" action="/projects"><input name="name"></form>'
)


def part_three_findings(readme: str) -> list[str]:
    """Every way the README's fresh-copy block is not the three commands a reader types.

    The block is the README's only fenced block whose first line begins `git clone`. It is exactly
    three commands, one to a line: the clone of the public address, a move into the tracker's
    directory, and the start. None of them names uv.
    """
    blocks = [
        block for block in fenced_blocks(readme) if block and block[0].startswith(CLONE_COMMAND)
    ]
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
    """A finding when anything answers at the loopback address: only a refused connection is free."""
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
        findings.append(f"the saved data location {location} is outside the clone")
    if location.parts[-len(PRODUCT_DATA_END) :] != PRODUCT_DATA_END:
        findings.append(f"the saved data location {location} does not end in {PRODUCT_DATA_END}")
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
STAND_IN_DEADLINE_SECONDS = 4
STAND_IN_COMMANDS = [f"cd {CLONED_PRODUCT}", START_LINE]
CLONE_DIRECTORY = "kensaiapp-workshop"
GIT_QUIETLY = ["git", "-c", "core.hooksPath=/dev/null", "-c", "commit.gpgsign=false"]
STAND_IN_IDENTITY = ["-c", "user.name=stand-in", "-c", "user.email=stand-in@example.invalid"]
_STAND_IN_HEAD = (
    "import time\nfrom pathlib import Path\n"
    f"LINE = {READY_PREFIX!r} + str(Path(__file__).resolve().parent / 'data') + {READY_SUFFIX!r}\n"
)
OUTSIDE_LINE = f"{READY_PREFIX}/nowhere/products/tracker18/data{READY_SUFFIX}"


def _data_state(directory: Path) -> dict[str, bytes] | None:
    """The bytes of every file under the directory, or None when there is no directory."""
    if not directory.exists():
        return None
    return {
        str(path.relative_to(directory)): path.read_bytes()
        for path in sorted(directory.rglob("*"))
        if path.is_file()
    }


def _stand_in_source(tmp_path: Path, program: str) -> Path:
    """A Git repository whose tracker directory holds a stand-in `main.py`, committed."""
    source = tmp_path / "source"
    tracker = source / "products" / "tracker18"
    tracker.mkdir(parents=True)
    (tracker / "main.py").write_text(_STAND_IN_HEAD + program, encoding="utf-8")
    subprocess.run([*GIT_QUIETLY, "init", "--quiet", str(source)], check=True)
    subprocess.run([*GIT_QUIETLY, "-C", str(source), "add", "."], check=True)
    commit = [*GIT_QUIETLY, *STAND_IN_IDENTITY, "-C", str(source), "commit", "--quiet", "-m", "x"]
    subprocess.run(commit, check=True)
    return source


def _stand_in_run(tmp_path: Path, program: str) -> FreshCloneRun:
    return run_fresh_clone(
        STAND_IN_COMMANDS,
        source=_stand_in_source(tmp_path, program),
        clone_name=CLONE_DIRECTORY,
        port=_free_port(),
        deadline_seconds=STAND_IN_DEADLINE_SECONDS,
    )


def _nothing_of_the_run_is_left(run: FreshCloneRun) -> bool:
    try:
        os.killpg(run.group, 0)
    except ProcessLookupError:
        return not run.scratch.exists()
    return False


def test_the_readmes_fresh_copy_commands_start_the_tracker_from_a_fresh_clone() -> None:
    block = clone_block(README.read_text(encoding="utf-8"))
    assert block is not None
    port = main.ADDRESS[1]
    data = PRODUCT_ROOT / "data"
    before = _data_state(data)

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
    assert _data_state(data) == before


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


def test_a_run_that_answers_with_a_wrong_first_line_fails_the_run(tmp_path: Path) -> None:
    run = _stand_in_run(tmp_path, f"print({OUTSIDE_LINE!r}, flush=True)\ntime.sleep(60)\n")
    assert any("outside the clone" in finding for finding in run.findings)
    assert _nothing_of_the_run_is_left(run)


def test_a_tracker_that_is_still_running_when_the_run_fails_is_stopped(tmp_path: Path) -> None:
    run = _stand_in_run(tmp_path, "print(LINE, flush=True)\ntime.sleep(60)\n")
    assert any("page" in finding for finding in run.findings)
    assert _nothing_of_the_run_is_left(run)

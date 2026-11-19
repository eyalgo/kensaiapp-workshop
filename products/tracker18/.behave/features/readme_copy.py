"""A copy of the repository, and the README's commands typed in it the way a reader types them.

The README is read from the tracker's folder, the one these scenarios sit in. Its command blocks are
the fenced blocks it holds. The copy is built from the files on disk: every file the repository that
holds the tracker's folder lists, each at its own path, except a listed file the disk no longer
holds. They are copied into a Git repository of their own in a scratch folder, and the copy is a
`git clone` of that repository. So an edit not yet saved to history is what a scenario types, a
scenario fetches nothing over the network, and it never runs in, writes to or changes the checkout
it was started from, its saved data included.

Each block is typed in a terminal of its own: one shell, run in the directory the README says to
type it in, with nothing to read on standard input and an empty home directory of the scenario's
own. Its `python3` is the interpreter Behave runs on, Python 3.11 or later, outside any virtual
environment. The terminal is stopped as a reader stops it, with Ctrl-C sent to everything running
in it.

Python's standard library only.
"""

from __future__ import annotations

import os
import queue
import shutil
import signal
import subprocess
import sys
import tempfile
import threading
from collections.abc import Iterable
from dataclasses import dataclass
from pathlib import Path

from started_tracker import TRACKER_FOLDER

README = TRACKER_FOLDER / "README.md"
FENCE = "```"
SECTION_MARK = "## "
CLONE_COMMAND = ("git", "clone")
GIT_SUFFIX = ".git"
COPY_NAME = "copy"
BUILT_NAME = "built"
GIT_ENTRY = ".git"
# The copy's own Git runs with no hooks, no signing and no background upkeep. Upkeep after the one
# commit packs the loose objects while the clone reads them, which fails the clone now and then.
GIT_QUIETLY = (
    "-c",
    "core.hooksPath=/dev/null",
    "-c",
    "commit.gpgsign=false",
    "-c",
    "gc.auto=0",
    "-c",
    "maintenance.auto=false",
)
BUILT_IDENTITY = ("-c", "user.name=readme-copy", "-c", "user.email=readme-copy@example.invalid")
HOME_NAME = "home"
BIN_NAME = "bin"
# Variables that name the scenario run's own environment, which a reader's terminal does not carry.
NOT_A_READERS = ("VIRTUAL_ENV", "PYTHONPATH", "PYTHONHOME", "UV_PROJECT_ENVIRONMENT")
FIRST_LINE_TIMEOUT_SECONDS = 60
STOP_TIMEOUT_SECONDS = 10
END_OF_OUTPUT = ""


def readme_text() -> str:
    return README.read_text(encoding="utf-8")


def _blocks(lines: list[str]) -> list[list[str]]:
    """Every fenced block in `lines`, each as its non-blank lines."""
    blocks: list[list[str]] = []
    current: list[str] | None = None
    for line in lines:
        if line.strip().startswith(FENCE):
            if current is None:
                current = []
            else:
                blocks.append(current)
                current = None
        elif current is not None and line.strip():
            current.append(line.strip())
    return blocks


def _sections(text: str) -> list[tuple[str, list[str]]]:
    """The README's level-two sections, in order, each as its heading and its lines."""
    sections: list[tuple[str, list[str]]] = []
    for line in text.splitlines():
        if line.startswith(SECTION_MARK):
            sections.append((line[len(SECTION_MARK) :].strip(), []))
        elif sections:
            sections[-1][1].append(line)
    return sections


def fresh_copy_commands() -> list[str]:
    """The README's one command block that begins with `git clone`."""
    found = [
        block
        for block in _blocks(readme_text().splitlines())
        if block and tuple(block[0].split()[:2]) == CLONE_COMMAND
    ]
    assert found, "The README holds no command block that begins with `git clone`."
    assert len(found) == 1, (
        f"The README holds {len(found)} command blocks that begin with `git clone`."
    )
    return found[0]


def section_commands(heading: str) -> list[str]:
    """The first command block of the README's level-two section headed `heading`."""
    for name, lines in _sections(readme_text()):
        if name == heading:
            blocks = _blocks(lines)
            assert blocks, f"The README's section {heading!r} holds no command block."
            return blocks[0]
    raise AssertionError(f"The README has no level-two section headed {heading!r}.")


def last_section_commands() -> tuple[str, list[str]]:
    """The heading of the README's last level-two section, and that section's first command
    block."""
    sections = _sections(readme_text())
    assert sections, "The README has no level-two section."
    heading, lines = sections[-1]
    blocks = _blocks(lines)
    assert blocks, f"The README's last section, {heading!r}, holds no command block."
    return heading, blocks[0]


def _git_output(*arguments: str) -> str:
    """What `git <arguments>` wrote, untrimmed; the scenario fails when git does."""
    done = subprocess.run(
        ["git", *arguments],
        stdin=subprocess.DEVNULL,
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        text=True,
        check=False,
    )
    assert done.returncode == 0, f"git {' '.join(arguments)} failed: {done.stdout}"
    return done.stdout


def _git(*arguments: str) -> str:
    return _git_output(*arguments).strip()


def _directory_a_clone_makes(address: str) -> str:
    """The directory `git clone <address>` makes, as git names it: the address's last part, without
    a trailing `.git`."""
    name = address.rstrip("/").rsplit("/", 1)[-1].removesuffix(GIT_SUFFIX)
    assert name, f"The clone command's address {address!r} names no directory."
    return name


@dataclass
class Scratch:
    """A scratch folder of a scenario's own: where commands are typed, an empty home directory, and
    a directory holding nothing but the `python3` the terminals use."""

    root: Path
    home: Path
    bin: Path

    def remove(self) -> None:
        shutil.rmtree(self.root, ignore_errors=True)


def new_scratch() -> Scratch:
    root = Path(tempfile.mkdtemp(prefix="tracker-readme-")).resolve()
    home = root / HOME_NAME
    home.mkdir()
    bin_folder = root / BIN_NAME
    bin_folder.mkdir()
    interpreter = Path(getattr(sys, "_base_executable", sys.executable)).resolve()
    (bin_folder / "python3").symlink_to(interpreter)
    return Scratch(root=root, home=home, bin=bin_folder)


def _repository_root(folder: Path) -> Path:
    """The top of the Git repository that holds `folder`: the nearest one above it with `.git`."""
    for candidate in (folder, *folder.parents):
        if (candidate / GIT_ENTRY).exists():
            return candidate
    raise AssertionError(f"{folder} is not inside a Git repository.")


def _files_on_disk(repository: Path) -> list[str]:
    """The paths the repository's index lists, less each one the disk no longer holds. A deletion
    that is not staged leaves the file in the index, so the listing alone would name it."""
    listing = _git_output("-C", str(repository), "ls-files", "-z")
    return [
        name
        for name in filter(None, listing.split("\0"))
        if (repository / name).is_symlink() or (repository / name).is_file()
    ]


def clone_repository(scratch: Scratch, name: str) -> Path:
    """A `git clone` of the whole repository that holds the tracker's folder, built from its files
    as they stand on disk and made at `name` inside the scratch folder. Each file the index lists
    and the disk holds is copied to its own path in a Git repository of its own, which is cloned.
    So an edit not yet saved to history is in the copy, a file deleted from disk is not, and a file
    never staged is not copied. Nothing is fetched over the network, and nothing is written to the
    repository that holds the tracker."""
    repository = _repository_root(TRACKER_FOLDER)
    built = scratch.root / BUILT_NAME
    for path in _files_on_disk(repository):
        target = built / path
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(repository / path, target, follow_symlinks=False)
    _git(*GIT_QUIETLY, "init", "--quiet", str(built))
    _git(*GIT_QUIETLY, "-C", str(built), "add", "--force", "--all")
    _git(*GIT_QUIETLY, *BUILT_IDENTITY, "-C", str(built), "commit", "--quiet", "-m", "built")
    copy = scratch.root / name
    _git(*GIT_QUIETLY, "clone", "--quiet", str(built), str(copy))
    return copy


def clone_as_the_readme_says(scratch: Scratch, first_command: str) -> Path:
    """Stand in for the README's first command, `git clone <address>`: clone the repository under
    test into the directory that command would make, in the scratch folder."""
    words = first_command.split()
    assert len(words) == 3 and tuple(words[:2]) == CLONE_COMMAND, (
        "The README's first command for a fresh copy is not `git clone <address>`: "
        f"{first_command!r}"
    )
    return clone_repository(scratch, _directory_a_clone_makes(words[2]))


def fresh_copy(scratch: Scratch) -> Path:
    return clone_repository(scratch, COPY_NAME)


def _read_into(stream: Iterable[str], lines: queue.Queue[str]) -> None:
    for line in stream:
        lines.put(line.rstrip("\n"))
    lines.put(END_OF_OUTPUT)


def _collect_into(stream: Iterable[str], lines: list[str]) -> None:
    for line in stream:
        lines.append(line.rstrip("\n"))


def _readers_environment(scratch: Scratch) -> dict[str, str]:
    environment = {name: value for name, value in os.environ.items() if name not in NOT_A_READERS}
    environment["HOME"] = str(scratch.home)
    environment["PATH"] = os.pathsep.join([str(scratch.bin), os.environ.get("PATH", "")])
    return environment


@dataclass
class Terminal:
    """One terminal the commands were typed in, and the first line it showed."""

    process: subprocess.Popen[str]
    first_line: str
    errors: list[str]
    error_reader: threading.Thread

    def stop(self) -> None:
        """Press Ctrl-C in the terminal, and wait for what runs in it to end. What has not ended by
        then is killed, so a scenario never leaves a tracker running."""
        if self.process.poll() is None:
            try:
                os.killpg(self.process.pid, signal.SIGINT)
                self.process.wait(timeout=STOP_TIMEOUT_SECONDS)
            except ProcessLookupError:
                pass
            except subprocess.TimeoutExpired:
                os.killpg(self.process.pid, signal.SIGKILL)
                self.process.wait()
        self.error_reader.join(timeout=STOP_TIMEOUT_SECONDS)

    def is_running(self) -> bool:
        return self.process.poll() is None


def type_in_a_terminal(commands: list[str], where: Path, scratch: Scratch) -> Terminal:
    """Type `commands`, one after the other, in a new terminal opened at `where`, and give the
    terminal back once it has shown its first line."""
    process = subprocess.Popen(
        ["/bin/sh", "-c", "\n".join(["set -e", *commands])],
        cwd=where,
        env=_readers_environment(scratch),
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
    error_reader = threading.Thread(
        target=_collect_into, args=(process.stderr, errors), daemon=True
    )
    error_reader.start()
    try:
        first = output.get(timeout=FIRST_LINE_TIMEOUT_SECONDS)
    except queue.Empty:
        terminal = Terminal(process, END_OF_OUTPUT, errors, error_reader)
        terminal.stop()
        raise AssertionError(
            f"The terminal showed nothing within {FIRST_LINE_TIMEOUT_SECONDS} seconds of typing "
            f"{commands!r}. It wrote on standard error: {errors!r}"
        ) from None
    terminal = Terminal(process, first, errors, error_reader)
    if first == END_OF_OUTPUT:
        process.wait(timeout=STOP_TIMEOUT_SECONDS)
        terminal.stop()
        raise AssertionError(
            f"The commands {commands!r} ended with status {process.returncode} without showing a "
            f"line. They wrote on standard error: {errors!r}"
        )
    return terminal

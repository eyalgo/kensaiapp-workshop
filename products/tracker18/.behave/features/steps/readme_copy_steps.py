"""Steps that prove how the README scenarios build their copy of the repository: from the files on
disk, not by cloning the last commit.

The scenarios build a throwaway repository of their own in a scratch folder and point `readme_copy`
at it, so none of them reads from or writes to the checkout they were started from."""

from __future__ import annotations

import subprocess
from pathlib import Path
from unittest import mock

import readme_copy
from behave import given, then, when
from behave.runner import Context
from readme_copy import Scratch, new_scratch

THROWAWAY_NAME = "throwaway"
TRACKER_IN_REPOSITORY = Path("products", "tracker18")
COPY_NAME = "built-for-the-scenario"
SAVED_README = "The README as it was saved to history.\n"
EDITED_README = "The README as it is on disk, edited and not saved.\n"
TOP_FILE = "top.txt"
OTHER_FILE = "other.txt"
DELETED_FILE = "deleted.txt"
NEVER_STAGED_FILE = "never_staged.txt"
GIT_QUIETLY = ["git", "-c", "core.hooksPath=/dev/null", "-c", "commit.gpgsign=false"]
IDENTITY = ["-c", "user.name=readme-copy-check", "-c", "user.email=check@example.invalid"]


def _git(repository: Path, *arguments: str) -> None:
    subprocess.run(
        [*GIT_QUIETLY, *IDENTITY, "-C", str(repository), *arguments],
        stdin=subprocess.DEVNULL,
        capture_output=True,
        check=True,
    )


def _throwaway(context: Context) -> Path:
    repository: Path = context.throwaway
    return repository


def _tracker(context: Context) -> Path:
    return _throwaway(context) / TRACKER_IN_REPOSITORY


@given("a throwaway repository that holds a tracker folder, a file at its top and a saved README")
def a_throwaway_repository(context: Context) -> None:
    scratch: Scratch = new_scratch()
    context.add_cleanup(scratch.remove)
    context.scratch = scratch
    repository = scratch.root / THROWAWAY_NAME
    tracker = repository / TRACKER_IN_REPOSITORY
    tracker.mkdir(parents=True)
    (repository / TOP_FILE).write_text("a file at the top\n", encoding="utf-8")
    (tracker / "README.md").write_text(SAVED_README, encoding="utf-8")
    (tracker / OTHER_FILE).write_text("another file\n", encoding="utf-8")
    (tracker / DELETED_FILE).write_text("a file that will be deleted\n", encoding="utf-8")
    _git(repository, "init", "--quiet")
    _git(repository, "add", "--all")
    _git(repository, "commit", "--quiet", "-m", "saved")
    context.throwaway = repository
    # `readme_copy` finds the repository from the tracker's folder, so it is pointed at this one.
    patcher = mock.patch.object(readme_copy, "TRACKER_FOLDER", tracker)
    patcher.start()
    context.add_cleanup(patcher.stop)


@given("the throwaway repository's README is edited and the edit is not saved to history")
def the_readme_is_edited(context: Context) -> None:
    (_tracker(context) / "README.md").write_text(EDITED_README, encoding="utf-8")


@given("a file the throwaway repository lists is deleted from disk and the deletion is not staged")
def a_listed_file_is_deleted(context: Context) -> None:
    (_tracker(context) / DELETED_FILE).unlink()


@given("a file in the throwaway repository that was never staged")
def a_file_never_staged(context: Context) -> None:
    (_tracker(context) / NEVER_STAGED_FILE).write_text("never staged\n", encoding="utf-8")


def _every_file(repository: Path) -> dict[str, bytes]:
    """Every file under `repository`, its Git folder included, by path, with its bytes."""
    return {
        str(path.relative_to(repository)): path.read_bytes()
        for path in sorted(repository.rglob("*"))
        if path.is_file() and not path.is_symlink()
    }


@when("a copy of the throwaway repository is built for the README scenarios")
def a_copy_is_built(context: Context) -> None:
    context.throwaway_before = _every_file(_throwaway(context))
    context.copy = readme_copy.clone_repository(context.scratch, COPY_NAME)


@then("the copy's README is the edited one")
def the_copy_holds_the_edited_readme(context: Context) -> None:
    readme = Path(context.copy) / TRACKER_IN_REPOSITORY / "README.md"
    assert readme.read_text(encoding="utf-8") == EDITED_README, (
        f"The copy's README is not the one on disk: {readme.read_text(encoding='utf-8')!r}"
    )


@then("the copy holds no file that was deleted from disk")
def the_copy_lacks_the_deleted_file(context: Context) -> None:
    deleted = Path(context.copy) / TRACKER_IN_REPOSITORY / DELETED_FILE
    assert not deleted.exists(), f"The copy holds {deleted}, which the disk no longer held."


@then("the copy holds the file at the repository's top and the tracker folder's other files")
def the_copy_is_the_whole_repository(context: Context) -> None:
    copy = Path(context.copy)
    for name in (Path(TOP_FILE), TRACKER_IN_REPOSITORY / OTHER_FILE):
        assert (copy / name).is_file(), f"The copy holds no {name}."


@then("the copy holds no file that was never staged")
def the_copy_lacks_the_unstaged_file(context: Context) -> None:
    unstaged = Path(context.copy) / TRACKER_IN_REPOSITORY / NEVER_STAGED_FILE
    assert not unstaged.exists(), f"The copy holds {unstaged}, a file never staged."


@then(
    "the copy is cloned from a folder of its own inside the scenario's scratch folder, not from "
    "the repository it was built from"
)
def the_copy_is_cloned_from_a_folder_of_its_own(context: Context) -> None:
    scratch: Scratch = context.scratch
    copy = Path(context.copy).resolve()
    assert copy.is_relative_to(scratch.root), f"The copy is at {copy}, outside {scratch.root}."
    done = subprocess.run(
        ["git", "-C", str(copy), "config", "--get", "remote.origin.url"],
        stdin=subprocess.DEVNULL,
        capture_output=True,
        text=True,
        check=True,
    )
    origin = Path(done.stdout.strip()).resolve()
    assert origin.is_dir() and origin.is_relative_to(scratch.root), (
        f"The copy was cloned from {done.stdout.strip()!r}, not a folder inside {scratch.root}."
    )
    assert origin != _throwaway(context).resolve(), (
        f"The copy was cloned from the repository it was built from, {origin}."
    )


@then("the repository the copy was built from holds exactly what it held before")
def the_repository_is_as_it_was(context: Context) -> None:
    before: dict[str, bytes] = context.throwaway_before
    after = _every_file(_throwaway(context))
    changed = sorted(
        name for name in before.keys() | after.keys() if before.get(name) != after.get(name)
    )
    assert not changed, f"Building the copy changed these files of the repository: {changed}"

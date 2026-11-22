"""Layer-6 walk that holds the end-to-end harness to building, pulling and fetching nothing.

Checks SRS NFR-11 (the end-to-end run drives each of the three browsers) and acceptance criterion
AC-2 (the suite's end-to-end layer). NFDR QC-76 is the rule: a test fetches nothing, and an
end-to-end run never builds or pulls an image. So the module that creates containers raises
`ImageNotBuilt` where the image is missing, no module under `tests/e2e/` names the runtime's build
or pull path or starts the build script, a `Safari` session starts from a driver path, and no
module under `tests/` imports the setup tooling that fetches drivers. A separate check keeps the
harness from starting a local Chrome or Firefox driver. The walk reads every module as a syntax
tree through the shared reader, and each case plants a copy under a temporary directory to show the
walk can fail.
"""

from __future__ import annotations

import re
from collections.abc import Callable
from pathlib import Path

import pytest

CREATE_PATH = "/containers/create"
NOT_BUILT = "ImageNotBuilt"
BUILD_PATH = re.compile(r"(?<![A-Za-z_])/build(?![A-Za-z0-9_])")
PULL_PATHS = ("/images/create", "/images/pull")
BUILD_SCRIPT = "build.sh"
PROCESS_CALLS = frozenset({"run", "Popen", "call", "check_call", "check_output", "system", "popen"})
PROCESS_CALLS |= frozenset({"launch", "spawn", "execv", "execvp", "execl", "execlp"})
FETCH_MODULE = "fetch_drivers"
SAFARI = "Safari"
SERVICE = "Service"
LOCAL_DRIVERS = ("Chrome", "Firefox")
TESTS_FOLDER = "tests"
PYCACHE = "__pycache__"


def findings(*arguments):
    raise NotImplementedError


def fetcher_importers(*arguments):
    raise NotImplementedError


def driver_manager_findings(*arguments):
    raise NotImplementedError


def planted(end_to_end_walk_of: Callable, root: Path, source: str) -> list[str]:
    target = root / "tests" / "e2e" / "planted.py"
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text(source, encoding="utf-8")
    return findings(end_to_end_walk_of(root).modules())


def test_the_harness_as_it_stands_passes(end_to_end_walk_of: Callable) -> None:
    assert findings(end_to_end_walk_of().modules()) == []


def test_a_container_starting_module_that_raises_no_image_not_built_fails(
    end_to_end_walk_of: Callable, tmp_path: Path
) -> None:
    assert planted(end_to_end_walk_of, tmp_path, 'CREATE = "/containers/create"\n')


def test_a_container_starting_module_that_raises_image_not_built_passes(
    end_to_end_walk_of: Callable, tmp_path: Path
) -> None:
    source = 'CREATE = "/containers/create"\n\ndef find():\n    raise ImageNotBuilt("x")\n'
    assert planted(end_to_end_walk_of, tmp_path, source) == []


def test_a_planted_build_path_fails(end_to_end_walk_of: Callable, tmp_path: Path) -> None:
    assert planted(end_to_end_walk_of, tmp_path, 'PATH = "/build?t=x"\n')
    assert planted(end_to_end_walk_of, tmp_path, 'PATH = "/v1.43/build"\n')


def test_a_message_that_names_the_build_script_as_a_path_passes(
    end_to_end_walk_of: Callable, tmp_path: Path
) -> None:
    source = 'MESSAGE = "Build it with images/build.sh, then start the run again."\n'
    assert planted(end_to_end_walk_of, tmp_path, source) == []


def test_a_planted_pull_path_fails(end_to_end_walk_of: Callable, tmp_path: Path) -> None:
    assert planted(end_to_end_walk_of, tmp_path, 'PATH = "/images/create?fromImage=x"\n')


def test_a_planted_process_call_naming_the_build_script_fails(
    end_to_end_walk_of: Callable, tmp_path: Path
) -> None:
    source = 'import subprocess\nsubprocess.run(["bash", "images/build.sh"])\n'
    assert planted(end_to_end_walk_of, tmp_path, source)


def test_a_planted_safari_call_with_no_driver_path_fails(
    end_to_end_walk_of: Callable, tmp_path: Path
) -> None:
    assert planted(end_to_end_walk_of, tmp_path, "driver = Safari()\n")


def test_a_planted_safari_call_with_a_driver_path_passes(
    end_to_end_walk_of: Callable, tmp_path: Path
) -> None:
    source = 'driver = Safari(service=Service(executable_path="/usr/bin/safaridriver"))\n'
    assert planted(end_to_end_walk_of, tmp_path, source) == []


def test_a_planted_import_of_fetch_drivers_fails(tmp_path: Path) -> None:
    target = tmp_path / "tests" / "unit" / "test_planted.py"
    target.parent.mkdir(parents=True)
    target.write_text("import fetch_drivers\n", encoding="utf-8")
    other = tmp_path / "tests" / "unit" / "test_other.py"
    other.write_text("from tools import fetch_drivers\n", encoding="utf-8")
    assert len(fetcher_importers(tmp_path)) == 2


def test_the_tests_as_they_stand_import_no_fetcher() -> None:
    assert fetcher_importers(Path(__file__).resolve().parents[2]) == []


def test_the_harness_builds_no_local_chrome_or_firefox_driver(end_to_end_walk_of: Callable) -> None:
    assert driver_manager_findings(end_to_end_walk_of().modules()) == []


def test_a_planted_local_chrome_or_firefox_driver_fails_in_its_own_test_function(
    end_to_end_walk_of: Callable, tmp_path: Path
) -> None:
    for browser in ("Chrome", "Firefox"):
        source = f"from selenium import webdriver\ndriver = webdriver.{browser}()\n"
        assert planted(end_to_end_walk_of, tmp_path, source) == []
        assert driver_manager_findings(end_to_end_walk_of(tmp_path).modules())


def test_a_planted_safari_with_no_driver_path_fails_the_driver_manager_check(
    end_to_end_walk_of: Callable, tmp_path: Path
) -> None:
    planted(end_to_end_walk_of, tmp_path, "driver = Safari()\n")
    assert driver_manager_findings(end_to_end_walk_of(tmp_path).modules())


def test_a_folder_with_no_module_fails(end_to_end_walk_of: Callable, tmp_path: Path) -> None:
    (tmp_path / "tests" / "e2e").mkdir(parents=True)
    with pytest.raises(AssertionError):
        findings(end_to_end_walk_of(tmp_path).modules())

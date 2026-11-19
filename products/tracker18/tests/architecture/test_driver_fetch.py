"""Layer-6 walks that keep the driver-fetch script apart: no test runs it, and only it imports Selenium.

Checks SRS NFR-11 (the end-to-end run needs a browser driver for each of the four browsers) and
acceptance criterion AC-2 (the suite's end-to-end layer). NFDR QC-76 is the first clause: the
driver-fetch script is run by hand and by no test, so no module under `tests/` or `.behave/` imports
it, loads it or starts it. QC-74 and QC-19 are the second: Selenium belongs to that one script, and
to the end-to-end harness when a change builds it, so no other module imports `selenium`. Each walk
reads the tree from disk, and each case plants a tree under a temporary directory to show the walk
can fail, so a walk that read nothing, or read the wrong files, would not pass.
"""

from __future__ import annotations

import ast
import os
from pathlib import Path

import pytest

PRODUCT_ROOT = Path(__file__).resolve().parent.parent.parent
THE_SCRIPT = "tests/e2e/fetch_drivers.py"
SCRIPT_NAME = "fetch_drivers"
PYCACHE = "__pycache__"
VIRTUAL_ENVIRONMENTS = (".venv", ".behave/.venv")
# Calls that import, load or run code, whatever module they come from.
LOADING_NAMES = frozenset(
    {
        "import_module",
        "__import__",
        "spec_from_file_location",
        "SourceFileLoader",
        "SourcelessFileLoader",
        "ExtensionFileLoader",
        "run_path",
        "run_module",
    }
)
LOADING_CALLS = frozenset({"os.system", "os.popen"})
SELENIUM = "selenium"
CANNOT_BE_PARSED = "module cannot be parsed"


def plant(root: Path, relative: str, source: str) -> None:
    target = root / relative
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text(source, encoding="utf-8")


def test_no_test_imports_or_runs_the_driver_fetch() -> None:
    """The real tree: no module under `tests/` or `.behave/` imports or runs the script."""
    assert driver_fetch_users(PRODUCT_ROOT) == []


PLANTED_USES = [
    pytest.param("tests/unit/test_x.py", "import fetch_drivers\n", id="import-by-name"),
    pytest.param(
        "tests/unit/test_x.py", "import tests.e2e.fetch_drivers\n", id="import-dotted-path"
    ),
    pytest.param(
        "tests/unit/test_x.py", "from tests.e2e import fetch_drivers\n", id="from-import-alias"
    ),
    pytest.param(
        "tests/unit/test_x.py",
        "from tests.e2e.fetch_drivers import main\n",
        id="from-the-module-import-a-name",
    ),
    pytest.param(
        "tests/e2e/test_x.py", "from . import fetch_drivers\n", id="relative-import-in-e2e"
    ),
    pytest.param(
        "tests/unit/test_x.py",
        'import importlib\nimportlib.import_module("tests.e2e.fetch_drivers")\n',
        id="importlib-import-module",
    ),
    pytest.param(
        "tests/unit/test_x.py",
        "import importlib.util\n"
        'importlib.util.spec_from_file_location("m", "tests/e2e/fetch_drivers.py")\n',
        id="spec-from-file-location",
    ),
    pytest.param(
        "tests/unit/test_x.py",
        'import runpy\nrunpy.run_path("tests/e2e/fetch_drivers.py")\n',
        id="runpy-run-path",
    ),
    pytest.param(
        "tests/unit/test_x.py",
        'import subprocess\nsubprocess.run(["python", "tests/e2e/fetch_drivers.py"])\n',
        id="subprocess-run",
    ),
    pytest.param(
        "tests/unit/test_x.py",
        'import os\nos.system("python tests/e2e/fetch_drivers.py")\n',
        id="os-system",
    ),
    pytest.param(
        ".behave/features/steps/steps.py",
        "import fetch_drivers\n",
        id="import-in-a-behave-step-module",
    ),
]


@pytest.mark.parametrize(("relative", "source"), PLANTED_USES)
def test_a_planted_use_of_the_driver_fetch_is_found(
    tmp_path: Path, relative: str, source: str
) -> None:
    """Each planted use gives one finding, and it names the planting module."""
    plant(tmp_path, "tests/unit/test_clean.py", "x = 1\n")
    plant(tmp_path, relative, source)
    findings = driver_fetch_users(tmp_path)
    assert len(findings) == 1
    assert findings[0].startswith(f"{relative}:")


def test_a_string_naming_the_driver_fetch_outside_a_call_is_no_use(tmp_path: Path) -> None:
    """A command line held as an expected string imports, loads and runs nothing."""
    plant(
        tmp_path,
        "tests/integration/test_readme.py",
        'EXPECTED = "uv run python tests/e2e/fetch_drivers.py"\n'
        'assert "fetch_drivers" in EXPECTED\n'
        'print("tests/e2e/fetch_drivers.py")\n',
    )
    assert driver_fetch_users(tmp_path) == []


def test_the_driver_fetch_is_not_read_as_an_importer_of_itself(tmp_path: Path) -> None:
    """The script's own file is left out, so a mention of its own name in it is no finding."""
    plant(tmp_path, "tests/unit/test_clean.py", "x = 1\n")
    plant(tmp_path, THE_SCRIPT, "import fetch_drivers\n")
    assert driver_fetch_users(tmp_path) == []


def test_the_virtual_environment_of_the_behave_folder_is_not_read_for_the_driver_fetch(
    tmp_path: Path,
) -> None:
    plant(tmp_path, "tests/unit/test_clean.py", "x = 1\n")
    plant(tmp_path, ".behave/.venv/lib/site.py", "import fetch_drivers\n")
    plant(tmp_path, "tests/unit/__pycache__/cached.py", "import fetch_drivers\n")
    assert driver_fetch_users(tmp_path) == []


def test_the_driver_fetch_walk_fails_when_it_reads_no_module(tmp_path: Path) -> None:
    (tmp_path / "tests").mkdir()
    with pytest.raises(NothingToWalk):
        driver_fetch_users(tmp_path)


def test_only_the_driver_fetch_imports_selenium() -> None:
    """The real tree: no module but the script imports `selenium`."""
    assert selenium_importers(PRODUCT_ROOT) == []


PLANTED_SELENIUM_IMPORTS = [
    pytest.param("domain/model.py", "import selenium\n", id="import-under-domain"),
    pytest.param(
        "tests/unit/test_x.py",
        "from selenium.webdriver import Chrome\n",
        id="from-import-under-unit-tests",
    ),
    pytest.param("tests/unit/test_x.py", "import selenium.webdriver\n", id="import-dotted"),
    pytest.param(
        "tests/unit/test_x.py", "from selenium import webdriver\n", id="from-import-submodule"
    ),
    pytest.param(
        ".behave/features/steps/steps.py", "import selenium\n", id="import-in-a-behave-step"
    ),
    pytest.param(
        "tests/e2e/harness.py", "import selenium\n", id="import-in-another-module-of-e2e"
    ),
]


@pytest.mark.parametrize(("relative", "source"), PLANTED_SELENIUM_IMPORTS)
def test_a_planted_selenium_import_is_found(tmp_path: Path, relative: str, source: str) -> None:
    """Each planted import is found once, and the finding names the planting module."""
    plant(tmp_path, "domain/clean.py", "x = 1\n")
    plant(tmp_path, relative, source)
    findings = selenium_importers(tmp_path)
    assert len(findings) == 1
    assert findings[0].startswith(f"{relative}:")


def test_the_driver_fetch_may_import_selenium(tmp_path: Path) -> None:
    plant(tmp_path, "domain/clean.py", "x = 1\n")
    plant(tmp_path, THE_SCRIPT, "import selenium\nfrom selenium.webdriver import Chrome\n")
    assert selenium_importers(tmp_path) == []


def test_a_module_that_only_names_selenium_in_a_string_is_no_importer(tmp_path: Path) -> None:
    plant(tmp_path, "domain/clean.py", 'NAME = "selenium"\nimport seleniumx\n')
    assert selenium_importers(tmp_path) == []


def test_the_virtual_environments_and_compiled_folders_are_not_read_for_selenium(
    tmp_path: Path,
) -> None:
    plant(tmp_path, "domain/clean.py", "x = 1\n")
    plant(tmp_path, ".venv/lib/site.py", "import selenium\n")
    plant(tmp_path, ".behave/.venv/lib/site.py", "import selenium\n")
    plant(tmp_path, "domain/__pycache__/cached.py", "import selenium\n")
    assert selenium_importers(tmp_path) == []


def test_the_selenium_walk_fails_when_it_reads_no_module(tmp_path: Path) -> None:
    plant(tmp_path, ".venv/lib/site.py", "import selenium\n")
    with pytest.raises(NothingToWalk):
        selenium_importers(tmp_path)

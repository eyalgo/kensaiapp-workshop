"""Layer-6 walks that keep each browser-driving library where it belongs.

Checks SRS NFR-11 (a driver for each of the three browsers, Chrome, Firefox and WebKit),
acceptance criterion AC-2 (the suite's end-to-end layer) and constraint C-8. NFDR QC-74 and QC-19
are the rule for `selenium`: it belongs to the end-to-end harness, so a module under `tests/e2e/`
may import it, and so may the Selenium adapter's own unit-test module,
`tests/unit/test_e2e_drivers.py`, which builds a checked mock of `WebDriver`; no other module may,
in the product, `tests/` or `.behave/`. The rule for `playwright` is the same, with `.behave/`
allowed as well and the WebKit adapter's own unit-test module, `tests/unit/test_e2e_webkit.py`,
in place of the Selenium one. An allowed file is one exact path, so a module whose name only begins
like it is not allowed. NFDR QC-76 holds the setup tooling
apart from the suite. The walks read the tree from disk, and each case plants a tree under a
temporary directory to show the walk can fail, so a walk that read nothing, or read the wrong
files, would not pass. They touch no network and start no process.
"""

from __future__ import annotations

import ast
import os
from pathlib import Path

import pytest

PRODUCT_ROOT = Path(__file__).resolve().parent.parent.parent
END_TO_END_FOLDER = "tests/e2e"
PYCACHE = "__pycache__"
VIRTUAL_ENVIRONMENTS = (".venv", ".behave/.venv")
SELENIUM = "selenium"
PLAYWRIGHT = "playwright"
BEHAVE_FOLDER = ".behave"
DRIVERS_UNIT_TESTS = "tests/unit/test_e2e_drivers.py"
WEBKIT_UNIT_TESTS = "tests/unit/test_e2e_webkit.py"
CANNOT_BE_PARSED = "module cannot be parsed"


class NothingToWalk(Exception):
    """The walk read no module, so a pass would prove nothing."""


def modules_under(root: Path, skipped: tuple[str, ...]) -> list[Path]:
    """Every `.py` file under `root`, as paths relative to `root`.

    `skipped` names folders by their path from `root`; `__pycache__` is skipped at any depth.
    Read from disk, never from a list. A walk that finds no module raises `NothingToWalk`.
    """
    found: list[Path] = []
    for directory, subdirectories, files in os.walk(root):
        relative = Path(directory).relative_to(root)
        subdirectories[:] = sorted(
            name
            for name in subdirectories
            if name != PYCACHE and (relative / name).as_posix() not in skipped
        )
        found += [relative / name for name in sorted(files) if name.endswith(".py")]
    if not found:
        raise NothingToWalk(f"no module under {root}")
    return found


def parse(root: Path, relative: Path) -> ast.Module | None:
    try:
        return ast.parse((root / relative).read_text(encoding="utf-8"))
    except (SyntaxError, UnicodeDecodeError):
        return None


def imports_library(node: ast.AST, library: str) -> bool:
    if isinstance(node, ast.Import):
        return any(alias.name.split(".")[0] == library for alias in node.names)
    if isinstance(node, ast.ImportFrom):
        return node.level == 0 and (node.module or "").split(".")[0] == library
    return False


def is_allowed(relative: Path, allowed: tuple[str, ...]) -> bool:
    """True for a module that is one of the allowed files, or under one of the allowed folders."""
    path = relative.as_posix()
    return any(path == entry or path.startswith(f"{entry}/") for entry in allowed)


def library_importers(root: Path, library: str, allowed: tuple[str, ...]) -> list[str]:
    """One finding for each import of `library` in a module outside the `allowed` paths.

    An allowed path is a folder, which allows every module under it, or one file, which allows
    that file alone.

    Reads every module under the product root, `tests/` and `.behave/` included, and skips the
    root `.venv/`, which holds the library's own modules once `uv sync` has run, and
    `.behave/.venv/`. A module that cannot be parsed is a finding, and a tree with no module fails.
    """
    findings: list[str] = []
    for relative in modules_under(root, VIRTUAL_ENVIRONMENTS):
        if is_allowed(relative, allowed):
            continue
        tree = parse(root, relative)
        if tree is None:
            findings.append(f"{relative.as_posix()}: {CANNOT_BE_PARSED}")
            continue
        findings += [
            f"{relative.as_posix()}:{node.lineno}: imports {library}"
            for node in ast.walk(tree)
            if imports_library(node, library)
        ]
    return findings


def selenium_importers(root: Path) -> list[str]:
    """`selenium` is allowed in `tests/e2e/` and in the Selenium adapter's unit tests."""
    return library_importers(root, SELENIUM, (END_TO_END_FOLDER, DRIVERS_UNIT_TESTS))


def playwright_importers(root: Path) -> list[str]:
    """`playwright` is allowed in `tests/e2e/`, `.behave/` and the WebKit adapter's unit tests."""
    return library_importers(
        root, PLAYWRIGHT, (END_TO_END_FOLDER, BEHAVE_FOLDER, WEBKIT_UNIT_TESTS)
    )


def plant(root: Path, relative: str, source: str) -> None:
    target = root / relative
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text(source, encoding="utf-8")


def test_no_module_but_one_under_the_end_to_end_folder_imports_selenium():
    """The real tree: no module outside `tests/e2e/` imports `selenium`."""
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
]


@pytest.mark.parametrize(("relative", "source"), PLANTED_SELENIUM_IMPORTS)
def test_a_planted_selenium_import_outside_the_end_to_end_folder_is_found(
    tmp_path, relative, source
):
    """Each planted import is found once, and the finding names the planting module."""
    plant(tmp_path, "domain/clean.py", "x = 1\n")
    plant(tmp_path, relative, source)
    findings = selenium_importers(tmp_path)
    assert len(findings) == 1
    assert findings[0].startswith(f"{relative}:")


def test_a_selenium_import_under_the_end_to_end_folder_is_allowed(tmp_path):
    plant(tmp_path, "domain/clean.py", "x = 1\n")
    plant(tmp_path, "tests/e2e/harness.py", "import selenium\n")
    assert selenium_importers(tmp_path) == []


def test_a_module_that_only_names_selenium_in_a_string_is_no_importer(tmp_path):
    plant(tmp_path, "domain/clean.py", 'NAME = "selenium"\nimport seleniumx\n')
    assert selenium_importers(tmp_path) == []


def test_the_virtual_environments_and_compiled_folders_are_not_read(tmp_path):
    plant(tmp_path, "domain/clean.py", "x = 1\n")
    plant(tmp_path, ".venv/lib/site.py", "import selenium\n")
    plant(tmp_path, ".behave/.venv/lib/site.py", "import selenium\n")
    plant(tmp_path, "domain/__pycache__/cached.py", "import selenium\n")
    assert selenium_importers(tmp_path) == []


def test_a_module_that_cannot_be_parsed_is_a_finding(tmp_path):
    """A module the walk cannot read is reported, never skipped as if it held no import."""
    plant(tmp_path, "domain/broken.py", "def (:\n")
    assert selenium_importers(tmp_path) == ["domain/broken.py: module cannot be parsed"]


def test_the_walk_fails_when_it_reads_no_module(tmp_path):
    plant(tmp_path, ".venv/lib/site.py", "import selenium\n")
    with pytest.raises(NothingToWalk):
        selenium_importers(tmp_path)


def test_no_module_outside_the_end_to_end_folder_and_the_behave_folder_imports_playwright():
    """The real tree: only `tests/e2e/` and `.behave/` import `playwright`."""
    assert playwright_importers(PRODUCT_ROOT) == []


def test_a_planted_import_playwright_under_domain_is_reported_with_its_line(tmp_path):
    plant(tmp_path, "domain/model.py", "import playwright\n")
    assert playwright_importers(tmp_path) == ["domain/model.py:1: imports playwright"]


def test_a_planted_from_playwright_sync_api_import_under_unit_tests_is_reported(tmp_path):
    plant(tmp_path, "domain/clean.py", "x = 1\n")
    plant(tmp_path, "tests/unit/test_x.py", "from playwright.sync_api import Page\n")
    findings = playwright_importers(tmp_path)
    assert len(findings) == 1
    assert findings[0].startswith("tests/unit/test_x.py:")


def test_a_planted_playwright_import_under_the_end_to_end_folder_is_not_a_finding(tmp_path):
    plant(tmp_path, "domain/clean.py", "x = 1\n")
    plant(tmp_path, "tests/e2e/webkit.py", "from playwright.sync_api import sync_playwright\n")
    assert playwright_importers(tmp_path) == []


def test_a_planted_playwright_import_under_a_behave_features_folder_is_not_a_finding(tmp_path):
    plant(tmp_path, "domain/clean.py", "x = 1\n")
    plant(tmp_path, ".behave/features/steps/steps.py", "import playwright\n")
    assert playwright_importers(tmp_path) == []


def test_a_planted_module_that_cannot_be_parsed_is_a_playwright_finding(tmp_path):
    plant(tmp_path, "domain/broken.py", "def (:\n")
    assert playwright_importers(tmp_path) == ["domain/broken.py: module cannot be parsed"]


def test_the_playwright_walk_over_a_tree_with_no_module_fails(tmp_path):
    with pytest.raises(NothingToWalk):
        playwright_importers(tmp_path)


def test_the_playwright_walk_skips_the_virtual_environments_and_compiled_folders(tmp_path):
    plant(tmp_path, "domain/clean.py", "x = 1\n")
    plant(tmp_path, ".venv/lib/site.py", "import playwright\n")
    plant(tmp_path, ".behave/.venv/lib/site.py", "import playwright\n")
    plant(tmp_path, "domain/__pycache__/cached.py", "import playwright\n")
    assert playwright_importers(tmp_path) == []


def test_each_library_is_allowed_only_where_its_own_rule_says(tmp_path):
    """`selenium` is a finding under `.behave/`, where `playwright` is not, and the reverse holds
    for neither: one walk, two rules."""
    plant(tmp_path, ".behave/features/steps/steps.py", "import selenium\nimport playwright\n")
    assert selenium_importers(tmp_path) == [".behave/features/steps/steps.py:1: imports selenium"]
    assert playwright_importers(tmp_path) == []


def test_a_selenium_import_in_the_drivers_unit_tests_is_allowed(tmp_path):
    """The Selenium adapter's own unit-test module builds a checked mock of `WebDriver`."""
    plant(tmp_path, "domain/clean.py", "x = 1\n")
    plant(tmp_path, "tests/unit/test_e2e_drivers.py", "from selenium.webdriver import Chrome\n")
    assert selenium_importers(tmp_path) == []


def test_a_selenium_import_in_the_webkit_unit_tests_is_a_finding(tmp_path):
    """The allowance is one named file: the other adapter's unit tests do not get it."""
    plant(tmp_path, "domain/clean.py", "x = 1\n")
    plant(tmp_path, "tests/unit/test_e2e_webkit.py", "import selenium\n")
    assert selenium_importers(tmp_path) == ["tests/unit/test_e2e_webkit.py:1: imports selenium"]


def test_a_playwright_import_in_the_webkit_unit_tests_is_allowed(tmp_path):
    """The WebKit adapter's own unit-test module builds checked mocks of Playwright's classes."""
    plant(tmp_path, "domain/clean.py", "x = 1\n")
    plant(tmp_path, "tests/unit/test_e2e_webkit.py", "from playwright.sync_api import Page\n")
    assert playwright_importers(tmp_path) == []


def test_a_playwright_import_in_the_drivers_unit_tests_is_a_finding(tmp_path):
    """The allowance is one named file: the other adapter's unit tests do not get it."""
    plant(tmp_path, "domain/clean.py", "x = 1\n")
    plant(tmp_path, "tests/unit/test_e2e_drivers.py", "import playwright\n")
    assert playwright_importers(tmp_path) == [
        "tests/unit/test_e2e_drivers.py:1: imports playwright"
    ]


def test_a_module_whose_path_only_starts_like_an_allowed_file_is_still_a_finding(tmp_path):
    """An allowed file is an exact path: a longer name that begins with it is not allowed."""
    plant(tmp_path, "domain/clean.py", "x = 1\n")
    plant(tmp_path, "tests/unit/test_e2e_drivers_extra.py", "import selenium\n")
    plant(tmp_path, "tests/unit/test_e2e_webkit_extra.py", "import playwright\n")
    assert selenium_importers(tmp_path) == [
        "tests/unit/test_e2e_drivers_extra.py:1: imports selenium"
    ]
    assert playwright_importers(tmp_path) == [
        "tests/unit/test_e2e_webkit_extra.py:1: imports playwright"
    ]

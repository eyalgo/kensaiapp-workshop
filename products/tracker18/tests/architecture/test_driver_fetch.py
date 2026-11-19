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


class NothingToWalk(Exception):
    """The walk read no module, so a pass would prove nothing."""


def modules_under(root: Path, folders: tuple[str, ...], skipped: tuple[str, ...]) -> list[Path]:
    """Every `.py` file under the named folders of `root`, as paths relative to `root`.

    `skipped` names folders by their path from `root`; `__pycache__` is skipped at any depth.
    Read from disk, never from a list. A walk that finds no module raises `NothingToWalk`.
    """
    found: list[Path] = []
    for folder in folders:
        for directory, subdirectories, files in os.walk(root / folder):
            relative = Path(directory).relative_to(root)
            subdirectories[:] = sorted(
                name
                for name in subdirectories
                if name != PYCACHE and (relative / name).as_posix() not in skipped
            )
            found += [relative / name for name in sorted(files) if name.endswith(".py")]
    if not found:
        raise NothingToWalk(f"no module under {', '.join(folders)} in {root}")
    return found


def parse(root: Path, relative: Path) -> ast.Module | None:
    try:
        return ast.parse((root / relative).read_text(encoding="utf-8"))
    except (SyntaxError, UnicodeDecodeError):
        return None


def dotted(node: ast.expr) -> str:
    """`a.b.c` for a chain of attribute names ending in a name, and an empty string otherwise."""
    parts: list[str] = []
    while isinstance(node, ast.Attribute):
        parts.append(node.attr)
        node = node.value
    if isinstance(node, ast.Name):
        parts.append(node.id)
        return ".".join(reversed(parts))
    return ""


def imported_names(tree: ast.Module) -> dict[str, str]:
    """Each name a module's absolute imports bind under a name of their own, with the dotted
    name it stands for: `sp` for `subprocess` after `import subprocess as sp`, and `run` for
    `subprocess.run` after `from subprocess import run`."""
    names: dict[str, str] = {}
    for node in ast.walk(tree):
        if isinstance(node, ast.Import):
            names.update({alias.asname: alias.name for alias in node.names if alias.asname})
        elif isinstance(node, ast.ImportFrom) and node.level == 0 and node.module:
            names.update(
                {alias.asname or alias.name: f"{node.module}.{alias.name}" for alias in node.names}
            )
    return names


def resolved(name: str, names: dict[str, str]) -> str:
    """`name` with its first segment read through the module's imports."""
    head, dot, rest = name.partition(".")
    return f"{names[head]}{dot}{rest}" if head in names else name


def is_loading_call(call: ast.Call, names: dict[str, str]) -> bool:
    """Whether the call imports, loads or runs code: the import functions, a loader, `runpy`,
    a `subprocess` call, and `os.system`, `os.popen`, `os.exec*` and `os.spawn*`, under
    whatever name the module imported them by."""
    name = resolved(dotted(call.func), names)
    last = name.rsplit(".", 1)[-1]
    return (
        last in LOADING_NAMES
        or name in LOADING_CALLS
        or name.startswith("subprocess.")
        or (name.startswith("os.") and last.startswith(("exec", "spawn")))
    )


def names_the_script(node: ast.AST) -> bool:
    return any(
        isinstance(child, ast.Constant)
        and isinstance(child.value, str)
        and SCRIPT_NAME in child.value
        for child in ast.walk(node)
    )


def imports_the_script(node: ast.AST) -> bool:
    """An import statement with a `fetch_drivers` segment: absolute, relative or a from-alias."""
    if isinstance(node, ast.Import):
        return any(SCRIPT_NAME in alias.name.split(".") for alias in node.names)
    if isinstance(node, ast.ImportFrom):
        return SCRIPT_NAME in (node.module or "").split(".") or any(
            alias.name == SCRIPT_NAME for alias in node.names
        )
    return False


def runs_the_script(node: ast.AST, names: dict[str, str]) -> bool:
    """A loading call whose arguments hold a string naming the script by module or file name."""
    if not (isinstance(node, ast.Call) and is_loading_call(node, names)):
        return False
    return any(names_the_script(argument) for argument in (*node.args, *node.keywords))


def driver_fetch_users(root: Path) -> list[str]:
    """One finding for each import, load or run of the script, from a module under `tests/` or
    `.behave/`. The script's own file is not read as an importer."""
    findings: list[str] = []
    paths = modules_under(root, ("tests", ".behave"), (".behave/.venv",))
    for relative in paths:
        if relative.as_posix() == THE_SCRIPT:
            continue
        tree = parse(root, relative)
        if tree is None:
            findings.append(f"{relative.as_posix()}: {CANNOT_BE_PARSED}")
            continue
        names = imported_names(tree)
        findings += [
            f"{relative.as_posix()}:{node.lineno}: imports, loads or runs the driver fetch"
            for node in ast.walk(tree)
            if imports_the_script(node) or runs_the_script(node, names)
        ]
    return findings


def imports_selenium(node: ast.AST) -> bool:
    if isinstance(node, ast.Import):
        return any(alias.name.split(".")[0] == SELENIUM for alias in node.names)
    if isinstance(node, ast.ImportFrom):
        return node.level == 0 and (node.module or "").split(".")[0] == SELENIUM
    return False


def selenium_importers(root: Path) -> list[str]:
    """One finding for each import of `selenium` in any module but the driver-fetch script.

    Reads every module under the product root, `tests/` and `.behave/` included, and skips the
    root `.venv/`, which holds Selenium's own modules once `uv sync` has run, and `.behave/.venv/`.
    """
    findings: list[str] = []
    paths = modules_under(root, (".",), VIRTUAL_ENVIRONMENTS)
    for relative in paths:
        if relative.as_posix() == THE_SCRIPT:
            continue
        tree = parse(root, relative)
        if tree is None:
            findings.append(f"{relative.as_posix()}: {CANNOT_BE_PARSED}")
            continue
        findings += [
            f"{relative.as_posix()}:{node.lineno}: imports selenium"
            for node in ast.walk(tree)
            if imports_selenium(node)
        ]
    return findings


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
    pytest.param(
        "tests/unit/test_x.py", '__import__("tests.e2e.fetch_drivers")\n', id="dunder-import"
    ),
    pytest.param(
        "tests/unit/test_x.py",
        "import importlib.machinery\n"
        'importlib.machinery.SourceFileLoader("m", "tests/e2e/fetch_drivers.py")\n',
        id="file-loader",
    ),
    pytest.param(
        "tests/unit/test_x.py",
        'import runpy\nrunpy.run_module("tests.e2e.fetch_drivers")\n',
        id="runpy-run-module",
    ),
    pytest.param(
        "tests/unit/test_x.py",
        'import os\nos.execv("/usr/bin/python3", ["python3", "tests/e2e/fetch_drivers.py"])\n',
        id="os-exec",
    ),
    pytest.param(
        "tests/unit/test_x.py",
        'import subprocess as sp\nsp.run(["python", "tests/e2e/fetch_drivers.py"])\n',
        id="subprocess-under-another-name",
    ),
    pytest.param(
        "tests/unit/test_x.py",
        'from subprocess import run\nrun(["python", "tests/e2e/fetch_drivers.py"])\n',
        id="subprocess-function-imported-by-name",
    ),
    pytest.param(
        "tests/unit/test_x.py",
        'from os import system\nsystem("python tests/e2e/fetch_drivers.py")\n',
        id="os-system-imported-by-name",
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


def test_a_call_of_a_name_that_is_no_loader_is_no_use(tmp_path: Path) -> None:
    """A function of the test's own, or one imported from elsewhere, is no loader, whatever it is
    called and whatever string it is handed."""
    plant(
        tmp_path,
        "tests/integration/test_readme.py",
        "from tests.helpers import run\n"
        "def system(line):\n"
        "    return line\n"
        'run("tests/e2e/fetch_drivers.py")\n'
        'system("python tests/e2e/fetch_drivers.py")\n',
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
    pytest.param("tests/e2e/harness.py", "import selenium\n", id="import-in-another-module-of-e2e"),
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

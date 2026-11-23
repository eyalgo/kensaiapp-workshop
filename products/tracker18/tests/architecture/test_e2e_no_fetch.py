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

import ast
import re
from collections.abc import Callable
from dataclasses import dataclass
from pathlib import Path

import pytest

from tests.conftest import Module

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


# <walk>
def _last_name(node: ast.AST) -> str:
    if isinstance(node, ast.Name):
        return node.id
    if isinstance(node, ast.Attribute):
        return node.attr
    return ""


def _strings(tree: ast.AST) -> list[tuple[int, str]]:
    return [
        (node.lineno, node.value)
        for node in ast.walk(tree)
        if isinstance(node, ast.Constant) and isinstance(node.value, str)
    ]


def _calls(tree: ast.AST) -> list[ast.Call]:
    return [node for node in ast.walk(tree) if isinstance(node, ast.Call)]


def _raises_not_built(tree: ast.AST) -> bool:
    for node in ast.walk(tree):
        if isinstance(node, ast.Raise) and node.exc is not None:
            raised = node.exc.func if isinstance(node.exc, ast.Call) else node.exc
            if _last_name(raised) == NOT_BUILT:
                return True
    return False


def _names_a_driver_service(tree: ast.AST) -> bool:
    return any(
        _last_name(call.func) == SERVICE
        and any(keyword.arg == "executable_path" for keyword in call.keywords)
        for call in _calls(tree)
    )


@dataclass(frozen=True)
class SafariConstructor:
    """The names Selenium's `Safari` constructor is called under, across the harness.

    The harness hands the constructor in, so it is called under the keyword it was handed as
    (`safari=Safari`) and under the attribute that keyword's value is kept in (`self._safari`),
    as well as under its own name.
    """

    names: frozenset[str]
    attributes: frozenset[str]

    def called_by(self, call: ast.Call) -> bool:
        func = call.func
        if isinstance(func, ast.Name):
            return func.id in self.names
        return isinstance(func, ast.Attribute) and func.attr in self.attributes


def safari_constructor(modules: list[Module]) -> SafariConstructor:
    """`Safari`, with every keyword it is handed under and every attribute that keyword is kept in."""
    keywords = {
        keyword.arg
        for module in modules
        for call in _calls(module.tree)
        for keyword in call.keywords
        if keyword.arg and isinstance(keyword.value, ast.Name) and keyword.value.id == SAFARI
    }
    attributes = {
        target.attr
        for module in modules
        for node in ast.walk(module.tree)
        if isinstance(node, ast.Assign)
        and isinstance(node.value, ast.Name)
        and node.value.id in keywords
        for target in node.targets
        if isinstance(target, ast.Attribute)
    }
    return SafariConstructor(frozenset({SAFARI, *keywords}), frozenset({SAFARI, *attributes}))


def _safari_calls_without_a_service(
    tree: ast.AST, constructor: SafariConstructor
) -> list[ast.Call]:
    return [
        call
        for call in _calls(tree)
        if constructor.called_by(call)
        and not any(keyword.arg == "service" for keyword in call.keywords)
    ]


def _names_the_build_script(call: ast.Call) -> bool:
    return any(BUILD_SCRIPT in text for _, text in _strings(ast.Module(call.args, [])))


def _imports_the_fetcher(node: ast.AST) -> bool:
    if isinstance(node, ast.Import):
        return any(FETCH_MODULE in alias.name.split(".") for alias in node.names)
    if isinstance(node, ast.ImportFrom):
        names = [alias.name for alias in node.names]
        return FETCH_MODULE in (node.module or "").split(".") or FETCH_MODULE in names
    return False


def findings(modules: list[Module]) -> list[str]:
    """One finding for each way a module under `tests/e2e/` builds, pulls or fetches."""
    found: list[str] = []
    constructor = safari_constructor(modules)
    for module in modules:
        place = module.path.as_posix()
        tree = module.tree
        strings = _strings(tree)
        if any(CREATE_PATH in text for _, text in strings) and not _raises_not_built(tree):
            found.append(f"{place}: creates containers and never raises {NOT_BUILT}")
        for line, text in strings:
            if BUILD_PATH.search(text) or any(path in text for path in PULL_PATHS):
                found.append(f"{place}:{line}: names the runtime's build or pull path")
        found += [
            f"{place}:{call.lineno}: starts the build script"
            for call in _calls(tree)
            if _last_name(call.func) in PROCESS_CALLS and _names_the_build_script(call)
        ]
        if not _names_a_driver_service(tree):
            found += [
                f"{place}:{call.lineno}: starts Safari with no driver path"
                for call in _safari_calls_without_a_service(tree, constructor)
            ]
    return found


def fetcher_importers(root: Path) -> list[str]:
    """One finding for each import of the driver-fetching tooling in any module under `tests/`."""
    found: list[str] = []
    for path in sorted((root / TESTS_FOLDER).rglob("*.py")):
        relative = path.relative_to(root)
        if PYCACHE in relative.parts:
            continue
        tree = ast.parse(path.read_text(encoding="utf-8"))
        found += [
            f"{relative.as_posix()}:{node.lineno}: imports {FETCH_MODULE}"
            for node in ast.walk(tree)
            if _imports_the_fetcher(node)
        ]
    return found


def driver_manager_findings(modules: list[Module]) -> list[str]:
    """One finding for a local Chrome or Firefox driver, or a Safari with no driver path."""
    found: list[str] = []
    constructor = safari_constructor(modules)
    for module in modules:
        place = module.path.as_posix()
        for call in _calls(module.tree):
            func = call.func
            is_local = (
                isinstance(func, ast.Attribute)
                and func.attr in LOCAL_DRIVERS
                and _last_name(func.value) == "webdriver"
            )
            if is_local:
                found.append(f"{place}:{call.lineno}: builds a local {func.attr} driver")
        found += [
            f"{place}:{call.lineno}: creates Safari with no driver path"
            for call in _safari_calls_without_a_service(module.tree, constructor)
        ]
    return found


# </walk>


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


PLAYWRIGHT_INSTALL_FINDING = "runs Playwright's install"


def install_findings(end_to_end_walk_of: Callable, root: Path, source: str) -> list[str]:
    return [found for found in planted(end_to_end_walk_of, root, source) if "install" in found]


def test_a_planted_process_call_with_an_argument_list_naming_playwright_then_install_fails(
    end_to_end_walk_of: Callable, tmp_path: Path
) -> None:
    source = 'import subprocess\nsubprocess.run(["uv", "run", "playwright", "install", "webkit"])\n'
    assert install_findings(end_to_end_walk_of, tmp_path, source)


def test_a_planted_process_call_with_an_argument_list_naming_playwright_then_install_deps_fails(
    end_to_end_walk_of: Callable, tmp_path: Path
) -> None:
    source = (
        'import subprocess\nsubprocess.run(["uv", "run", "playwright", "install-deps", "webkit"])\n'
    )
    assert install_findings(end_to_end_walk_of, tmp_path, source)


def test_a_planted_process_call_with_one_command_string_holding_playwright_install_fails(
    end_to_end_walk_of: Callable, tmp_path: Path
) -> None:
    source = 'import os\nos.system("uv run playwright install webkit")\n'
    assert install_findings(end_to_end_walk_of, tmp_path, source)


def test_a_planted_call_of_the_function_in_playwrights_main_module_fails(
    end_to_end_walk_of: Callable, tmp_path: Path
) -> None:
    named = "from playwright.__main__ import main\nmain()\n"
    renamed = "from playwright.__main__ import main as run_it\nrun_it(['install'])\n"
    module = "import playwright.__main__ as m\nm.main()\n"
    dotted = "import playwright.__main__\nplaywright.__main__.main()\n"
    for source in (named, renamed, module, dotted):
        assert install_findings(end_to_end_walk_of, tmp_path, source), source


def test_a_planted_argument_list_bound_to_a_name_in_the_same_module_is_read_as_if_written_in_the_call(
    end_to_end_walk_of: Callable, tmp_path: Path
) -> None:
    source = (
        "import subprocess\n"
        'COMMAND = ["playwright", "install", "webkit"]\n'
        "subprocess.run(COMMAND)\n"
        'subprocess.check_call(args=("playwright", "install-deps"))\n'
    )
    assert len(install_findings(end_to_end_walk_of, tmp_path, source)) == 2


def test_a_process_call_imported_by_its_own_name_is_still_resolved(
    end_to_end_walk_of: Callable, tmp_path: Path
) -> None:
    source = 'from subprocess import run as launch_it\nlaunch_it(["playwright", "install"])\n'
    assert install_findings(end_to_end_walk_of, tmp_path, source)


def test_a_module_that_only_names_the_install_command_in_a_string_no_call_runs_passes(
    end_to_end_walk_of: Callable, tmp_path: Path
) -> None:
    source = (
        'MESSAGE = "Install the build once with uv run playwright install webkit, then go on."\n'
    )
    assert planted(end_to_end_walk_of, tmp_path, source) == []


def test_a_call_whose_last_name_only_resembles_a_process_call_is_not_an_install_finding(
    end_to_end_walk_of: Callable, tmp_path: Path
) -> None:
    source = 'driver.execute_script(["playwright", "install"])\n'
    assert planted(end_to_end_walk_of, tmp_path, source) == []


def test_a_process_call_that_does_not_name_playwright_install_passes(
    end_to_end_walk_of: Callable, tmp_path: Path
) -> None:
    source = 'import subprocess\nsubprocess.run(["uv", "run", "pytest"])\n'
    assert planted(end_to_end_walk_of, tmp_path, source) == []


def test_a_planted_safari_call_is_no_longer_a_finding(
    end_to_end_walk_of: Callable, tmp_path: Path
) -> None:
    assert planted(end_to_end_walk_of, tmp_path, "driver = Safari()\n") == []


def test_a_planted_safari_call_with_no_driver_path_fails(
    end_to_end_walk_of: Callable, tmp_path: Path
) -> None:
    assert planted(end_to_end_walk_of, tmp_path, "driver = Safari()\n")


def test_a_planted_safari_call_with_a_driver_path_passes(
    end_to_end_walk_of: Callable, tmp_path: Path
) -> None:
    source = 'driver = Safari(service=Service(executable_path="/usr/bin/safaridriver"))\n'
    assert planted(end_to_end_walk_of, tmp_path, source) == []


SAFARI_DRIVER_PATH_ARGUMENT = "service=self._service(executable_path=SAFARI_DRIVER)"


def plant_the_harness_without_safaris_driver_path(root: Path) -> None:
    """Copy the harness's Selenium adapter and its composition root, with Safari's path dropped."""
    harness = Path(__file__).resolve().parents[1] / "e2e"
    target = root / "tests" / "e2e"
    target.mkdir(parents=True)
    adapter = (harness / "drivers.py").read_text(encoding="utf-8")
    assert SAFARI_DRIVER_PATH_ARGUMENT in adapter
    without_path = adapter.replace(SAFARI_DRIVER_PATH_ARGUMENT, "")
    (target / "drivers.py").write_text(without_path, encoding="utf-8")
    root_module = (harness / "conftest.py").read_text(encoding="utf-8")
    (target / "conftest.py").write_text(root_module, encoding="utf-8")


def test_the_harness_with_its_safari_driver_path_dropped_fails(
    end_to_end_walk_of: Callable, tmp_path: Path
) -> None:
    plant_the_harness_without_safaris_driver_path(tmp_path)
    assert findings(end_to_end_walk_of(tmp_path).modules())


def test_the_harness_with_its_safari_driver_path_dropped_fails_the_driver_manager_check(
    end_to_end_walk_of: Callable, tmp_path: Path
) -> None:
    plant_the_harness_without_safaris_driver_path(tmp_path)
    assert driver_manager_findings(end_to_end_walk_of(tmp_path).modules())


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

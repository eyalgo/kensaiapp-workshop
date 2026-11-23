"""Layer-6 walk that holds the end-to-end harness to building, pulling and fetching nothing.

Checks SRS NFR-11 (the end-to-end run drives each of the three browsers) and acceptance criterion
AC-2 (the suite's end-to-end layer). NFDR QC-76 is the rule: a test fetches nothing, and an
end-to-end run never builds or pulls an image. So the module that creates containers raises
`ImageNotBuilt` where the image is missing, no module under `tests/e2e/` names the runtime's build
or pull path or starts the build script, no call under `tests/e2e/` runs Playwright's install, and
no module under `tests/` imports the setup tooling that fetches drivers. A separate check keeps
the harness from starting a local Chrome or Firefox driver. The walk reads every module as a syntax
tree through the shared reader, and each case plants a copy under a temporary directory to show the
walk can fail.
"""

from __future__ import annotations

import ast
import re
from collections.abc import Callable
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
PLAYWRIGHT = "playwright"
PLAYWRIGHT_MAIN = "playwright.__main__"
INSTALL_WORDS = ("install", "install-deps")
SUBPROCESS_STARTERS = frozenset(
    {"run", "call", "check_call", "check_output", "Popen", "getoutput", "getstatusoutput"}
)
OS_STARTERS = frozenset(
    {"system", "popen"}
    | {f"{family}{form}" for family in ("exec", "spawn") for form in ("l", "le", "lp", "lpe")}
    | {f"{family}{form}" for family in ("exec", "spawn") for form in ("v", "ve", "vp", "vpe")}
)
PROCESS_STARTERS = {"subprocess": SUBPROCESS_STARTERS, "os": OS_STARTERS}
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


def _bindings(tree: ast.AST) -> tuple[dict[str, str], dict[str, tuple[str, str]]]:
    """What the module's imports bind: names to modules, and names to (module, member)."""
    modules: dict[str, str] = {}
    members: dict[str, tuple[str, str]] = {}
    for node in ast.walk(tree):
        if isinstance(node, ast.Import):
            for alias in node.names:
                if alias.asname:
                    modules[alias.asname] = alias.name
                else:
                    modules[alias.name.split(".")[0]] = alias.name.split(".")[0]
        elif isinstance(node, ast.ImportFrom) and node.level == 0 and node.module:
            for alias in node.names:
                members[alias.asname or alias.name] = (node.module, alias.name)
    return modules, members


def _dotted(node: ast.AST) -> str:
    if isinstance(node, ast.Name):
        return node.id
    if isinstance(node, ast.Attribute):
        head = _dotted(node.value)
        return f"{head}.{node.attr}" if head else ""
    return ""


def _target(call: ast.Call, tree: ast.AST) -> tuple[str, str]:
    """The (module, function) a call reaches through the module's own imports, or empty."""
    modules, members = _bindings(tree)
    if isinstance(call.func, ast.Name):
        return members.get(call.func.id, ("", ""))
    head, _, rest = _dotted(call.func).partition(".")
    if not rest:
        return "", ""
    if head in modules:
        bound = modules[head]
    elif head in members:
        bound = ".".join(members[head])
    else:
        return "", ""
    module, _, function = f"{bound}.{rest}".rpartition(".")
    return module, function


def _assignments(tree: ast.AST) -> dict[str, list[ast.expr]]:
    found: dict[str, list[ast.expr]] = {}
    for node in ast.walk(tree):
        if isinstance(node, ast.Assign):
            for target in node.targets:
                if isinstance(target, ast.Name):
                    found.setdefault(target.id, []).append(node.value)
    return found


def _words(node: ast.AST, assigned: dict[str, list[ast.expr]], seen: frozenset[str]) -> list[str]:
    """The string items an argument holds, in order: a list or tuple flattened, a name followed."""
    if isinstance(node, ast.Constant) and isinstance(node.value, str):
        return [node.value]
    if isinstance(node, ast.List | ast.Tuple):
        return [word for item in node.elts for word in _words(item, assigned, seen)]
    if isinstance(node, ast.Name) and node.id not in seen:
        return [
            word
            for value in assigned.get(node.id, [])
            for word in _words(value, assigned, seen | {node.id})
        ]
    return []


def _names_playwright_install(words: list[str]) -> bool:
    if any(f"{PLAYWRIGHT} install" in word for word in words):
        return True
    return any(
        word == PLAYWRIGHT and any(later in INSTALL_WORDS for later in words[index + 1 :])
        for index, word in enumerate(words)
    )


def _runs_playwrights_install(call: ast.Call, tree: ast.AST) -> bool:
    """A process call with `playwright` then `install` in its arguments, or a call of the main."""
    module, function = _target(call, tree)
    if (module, function) == (PLAYWRIGHT_MAIN, "main"):
        return True
    if function not in PROCESS_STARTERS.get(module, frozenset()):
        return False
    assigned = _assignments(tree)
    arguments = [*call.args, *(keyword.value for keyword in call.keywords if keyword.arg == "args")]
    words = [word for argument in arguments for word in _words(argument, assigned, frozenset())]
    return _names_playwright_install(words)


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
        found += [
            f"{place}:{call.lineno}: runs Playwright's install"
            for call in _calls(tree)
            if _runs_playwrights_install(call, tree)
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
    """One finding for a local Chrome or Firefox driver."""
    found: list[str] = []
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


def test_a_planted_call_of_playwrights_main_reached_through_its_package_fails(
    end_to_end_walk_of: Callable, tmp_path: Path
) -> None:
    """QC-76 fails on any call of the function `python -m playwright` runs, so the module named off
    its package, `from playwright import __main__`, reaches it as surely as importing it does."""
    named = "from playwright import __main__\n__main__.main()\n"
    renamed = "from playwright import __main__ as entry\nentry.main(['install', 'webkit'])\n"
    for source in (named, renamed):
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


def test_a_folder_with_no_module_fails(end_to_end_walk_of: Callable, tmp_path: Path) -> None:
    (tmp_path / "tests" / "e2e").mkdir(parents=True)
    with pytest.raises(AssertionError):
        findings(end_to_end_walk_of(tmp_path).modules())

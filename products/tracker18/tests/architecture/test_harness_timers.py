"""Layer-6 walk of the suite: no test calls the timed-run harness without a timer of its own.

Checks SRS NFR-1 (an action stays fast with 1,000 tasks of 20 comments each, which the by-hand
timed run measures and no test of the suite does) and acceptance criterion AC-15 (the response
time). NFDR QC-48 is the clause: the harness in tests/timed_run.py defaults its timer to the
machine's clock for `main` and for some of its `measure_` functions, so a test that calls one with
no timer reads the clock and fails on a slow or loaded machine when nothing is wrong with the code.
The walk reads every module under a folder as a syntax tree, finds each call of a function of the
harness and fails on the ones that hand in no timer. It starts nothing and reads no clock, and the
harness's own function set is read from its file, so a function the harness gains is covered
without an edit here.
"""

from __future__ import annotations

import ast
from pathlib import Path

TESTS_DIRECTORY = Path(__file__).resolve().parent.parent
HARNESS = TESTS_DIRECTORY / "timed_run.py"

_HARNESS_NAME = "tests.timed_run"
_ENTRY_FUNCTION = "main"
_TIMED_PREFIXES = ("measure_", "timed_")
_TIMER = "timer"
_NO_MODULE_FINDING = "read no module: the folder holds no Python file"
_NO_HARNESS_CALL_FINDING = "found no harness call: no module of the folder calls the harness"


class _Module:
    """One walked module: its path under the folder, its tree and the names it binds."""

    def __init__(self, relative: str, tree: ast.Module) -> None:
        self.relative = relative
        self.tree = tree
        self.harness_names: set[str] = set()
        self.plain_import = False


def _harness_functions(harness: Path) -> dict[str, int | None]:
    """Each function of the harness the walk covers, with the place of its `timer`, if it has one."""
    tree = ast.parse(harness.read_text(encoding="utf-8"))
    functions: dict[str, int | None] = {}
    for node in tree.body:
        if isinstance(node, ast.FunctionDef) and _is_covered(node.name):
            places = [argument.arg for argument in (*node.args.posonlyargs, *node.args.args)]
            functions[node.name] = places.index(_TIMER) if _TIMER in places else None
    return functions


def _is_covered(name: str) -> bool:
    return name == _ENTRY_FUNCTION or name.startswith(_TIMED_PREFIXES)


def _read_module(folder: Path, path: Path) -> _Module:
    module = _Module(path.relative_to(folder).as_posix(), ast.parse(path.read_text("utf-8")))
    for node in ast.walk(module.tree):
        if isinstance(node, ast.Import):
            _bind_import(module, node)
    return module


def _bind_import(module: _Module, node: ast.Import) -> None:
    for alias in node.names:
        if alias.name != _HARNESS_NAME:
            continue
        if alias.asname:
            module.harness_names.add(alias.asname)
        else:
            module.plain_import = True


def _dotted(expression: ast.expr) -> str | None:
    if isinstance(expression, ast.Name):
        return expression.id
    if isinstance(expression, ast.Attribute):
        owner = _dotted(expression.value)
        return None if owner is None else f"{owner}.{expression.attr}"
    return None


def _denotes_harness(expression: ast.expr, module: _Module) -> bool:
    if isinstance(expression, ast.Name):
        return expression.id in module.harness_names
    return module.plain_import and _dotted(expression) == _HARNESS_NAME


def _harness_function(
    call: ast.Call, module: _Module, functions: dict[str, int | None]
) -> str | None:
    """The harness function this call makes, or None when it is no call of the harness."""
    target = call.func
    if isinstance(target, ast.Attribute) and target.attr in functions:
        return target.attr if _denotes_harness(target.value, module) else None
    return None


def _known_places(arguments: list[ast.expr]) -> tuple[int, bool]:
    """How many places the arguments fill before one is unknown, and whether one is."""
    count = 0
    for argument in arguments:
        if not isinstance(argument, ast.Starred):
            count += 1
        elif isinstance(argument.value, (ast.List, ast.Tuple)):
            inside, unknown = _known_places(argument.value.elts)
            count += inside
            if unknown:
                return count, True
        else:
            return count, True
    return count, False


def _unpacks_a_timer(keyword: ast.keyword) -> bool:
    if keyword.arg is not None or not isinstance(keyword.value, ast.Dict):
        return False
    return any(isinstance(key, ast.Constant) and key.value == _TIMER for key in keyword.value.keys)


def _hands_in_timer(call: ast.Call, timer_place: int | None) -> bool:
    if any(keyword.arg == _TIMER or _unpacks_a_timer(keyword) for keyword in call.keywords):
        return True
    if timer_place is None:
        return False
    known, _ = _known_places(call.args)
    return known > timer_place


def timerless_harness_calls(folder: Path, harness: Path) -> list[str]:
    """One line per call of a harness function under the folder that hands in no timer.

    The file that is the harness is not read. When the folder holds no module, or its modules hold
    no call of the harness, the one line returned says so, because a walk that found nothing to
    judge has proved nothing.
    """
    functions = _harness_functions(harness)
    paths = [path for path in folder.rglob("*.py") if path.resolve() != harness.resolve()]
    modules = sorted((_read_module(folder, path) for path in paths), key=lambda m: m.relative)
    if not modules:
        return [_NO_MODULE_FINDING]
    found = 0
    findings: list[tuple[str, int, int, str]] = []
    for module in modules:
        for node in ast.walk(module.tree):
            if not isinstance(node, ast.Call):
                continue
            function = _harness_function(node, module, functions)
            if function is None:
                continue
            found += 1
            if not _hands_in_timer(node, functions[function]):
                findings.append((module.relative, node.lineno, node.col_offset, function))
    if not found:
        return [_NO_HARNESS_CALL_FINDING]
    return [
        f"{relative}:{line}: {function} called with no timer"
        for relative, line, _, function in sorted(findings)
    ]


def _lines(*source: str) -> str:
    return "\n".join(source) + "\n"


def _read(tmp_path: Path, files: dict[str, str], harness: Path = HARNESS) -> list[str]:
    folder = tmp_path / "planted"
    folder.mkdir()
    for relative, text in files.items():
        target = folder / relative
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(text, encoding="utf-8")
    return timerless_harness_calls(folder, harness)


_IMPORT = "import tests.timed_run as harness"
_NO_MODULE = "read no module"
_NO_HARNESS_CALL = "found no harness call"


def _called(*calls: str) -> dict[str, str]:
    return {"test_planted.py": _lines(_IMPORT, *calls)}


def test_a_main_call_with_no_timer_fails_naming_its_module_and_line(tmp_path: Path) -> None:
    found = _read(tmp_path, _called("harness.main(tmp_path)"))
    assert found == ["test_planted.py:2: main called with no timer"]


def test_a_module_in_a_subfolder_is_named_by_its_path_under_the_folder(tmp_path: Path) -> None:
    found = _read(tmp_path, {"sub/test_planted.py": _lines(_IMPORT, "harness.main(tmp_path)")})
    assert found == ["sub/test_planted.py:2: main called with no timer"]


def test_a_measure_call_with_no_timer_fails(tmp_path: Path) -> None:
    found = _read(tmp_path, _called("harness.measure_task_volume(site, saved_data)"))
    assert found == ["test_planted.py:2: measure_task_volume called with no timer"]


def test_a_timed_call_with_no_timer_fails(tmp_path: Path) -> None:
    found = _read(tmp_path, _called("harness.timed_creates(site=s, to_time=[])"))
    assert found == ["test_planted.py:2: timed_creates called with no timer"]


def test_every_form_that_hands_in_a_timer_passes(tmp_path: Path) -> None:
    found = _read(
        tmp_path,
        _called(
            "harness.main(tmp_path, ticks)",
            "harness.measure_task_edit(site, data, ticks)",
            "harness.measure_comment_add(site=s, saved_data=d, timer=ticks)",
            'harness.main(tmp_path, **{"timer": ticks})',
            "harness.main(tmp_path, *[ticks])",
            "harness.main(tmp_path, ticks, **handed_in)",
        ),
    )
    assert found == []


def test_a_mapping_unpacked_by_name_shows_no_timer(tmp_path: Path) -> None:
    found = _read(tmp_path, _called("harness.main(tmp_path, **handed_in)"))
    assert found == ["test_planted.py:2: main called with no timer"]


def test_a_star_argument_that_is_not_a_display_makes_later_places_unknown(tmp_path: Path) -> None:
    found = _read(tmp_path, _called("harness.main(*args, ticks)"))
    assert found == ["test_planted.py:2: main called with no timer"]


def test_an_empty_star_display_hands_in_no_timer(tmp_path: Path) -> None:
    found = _read(tmp_path, _called("harness.main(tmp_path, *[])"))
    assert found == ["test_planted.py:2: main called with no timer"]


def test_a_star_display_inside_a_star_display_counts_its_items(tmp_path: Path) -> None:
    found = _read(tmp_path, _called("harness.main(tmp_path, *[*[ticks]])"))
    assert found == []


def test_an_unknown_inside_a_star_display_makes_later_places_unknown(tmp_path: Path) -> None:
    found = _read(tmp_path, _called("harness.main(tmp_path, *[*args], ticks)"))
    assert found == ["test_planted.py:2: main called with no timer"]


def test_a_keyword_only_timer_has_no_place(tmp_path: Path) -> None:
    found = _read(tmp_path, _called("harness.measure_comment_add(s, d, ticks)"))
    assert found == ["test_planted.py:2: measure_comment_add called with no timer"]


def test_the_function_set_is_the_harnesss_own(tmp_path: Path) -> None:
    planted_harness = tmp_path / "planted_harness.py"
    planted_harness.write_text(
        _lines("def measure_new_action(*, site, saved_data, timer):", "    return None"),
        encoding="utf-8",
    )
    found = _read(
        tmp_path,
        {
            "test_planted.py": _lines(
                "import tests.timed_run as h", "h.measure_new_action(site=s, saved_data=d)"
            )
        },
        harness=planted_harness,
    )
    assert found == ["test_planted.py:2: measure_new_action called with no timer"]


def test_the_harness_file_inside_the_folder_is_not_read(tmp_path: Path) -> None:
    found = _read(
        tmp_path,
        {
            "timed_run.py": _lines(
                "import tests.timed_run as harness",
                "def main(directory, timer=None):",
                "    harness.main(directory)",
            ),
            "test_sibling.py": _lines(_IMPORT, "harness.main(tmp_path, ticks)"),
        },
        harness=tmp_path / "planted" / "timed_run.py",
    )
    assert found == []


def test_findings_come_in_path_then_line_order(tmp_path: Path) -> None:
    found = _read(
        tmp_path,
        {
            "test_b.py": _lines(_IMPORT, "harness.main(tmp_path)", "harness.main(tmp_path)"),
            "test_a.py": _lines(_IMPORT, "harness.main(tmp_path)", "harness.main(tmp_path)"),
        },
    )
    assert found == [
        "test_a.py:2: main called with no timer",
        "test_a.py:3: main called with no timer",
        "test_b.py:2: main called with no timer",
        "test_b.py:3: main called with no timer",
    ]


def test_one_finding_per_call_when_a_module_holds_several(tmp_path: Path) -> None:
    found = _read(
        tmp_path,
        _called(
            "harness.main(tmp_path)",
            "harness.main(tmp_path, ticks)",
            "harness.measure_task_edit(site, data)",
        ),
    )
    assert found == [
        "test_planted.py:2: main called with no timer",
        "test_planted.py:4: measure_task_edit called with no timer",
    ]


def test_an_empty_folder_fails(tmp_path: Path) -> None:
    found = _read(tmp_path, {})
    assert len(found) == 1
    assert _NO_MODULE in found[0]


def test_a_folder_whose_modules_hold_no_harness_call_fails(tmp_path: Path) -> None:
    found = _read(tmp_path, {"test_other.py": _lines("import os", "os.getcwd()")})
    assert len(found) == 1
    assert _NO_HARNESS_CALL in found[0]


_FIXTURE_OF_THE_HARNESS = (
    "import importlib",
    "import pytest",
    "@pytest.fixture",
    "def runner():",
    '    return importlib.import_module("tests.timed_run")',
)
_FOUND_AT_LINE_TWO = ["test_planted.py:2: main called with no timer"]


def test_an_import_of_the_harness_under_another_name_is_read(tmp_path: Path) -> None:
    source = _lines("import tests.timed_run as h", "h.main(tmp_path)")
    assert _read(tmp_path, {"test_planted.py": source}) == _FOUND_AT_LINE_TWO


def test_a_plain_import_of_the_harness_is_read_by_its_full_name(tmp_path: Path) -> None:
    source = _lines("import tests.timed_run", "tests.timed_run.main(tmp_path)")
    assert _read(tmp_path, {"test_planted.py": source}) == _FOUND_AT_LINE_TWO


def test_a_from_import_of_the_harness_module_is_read(tmp_path: Path) -> None:
    found = _read(
        tmp_path,
        {
            "test_a.py": _lines("from tests import timed_run", "timed_run.main(tmp_path)"),
            "test_b.py": _lines("from tests import timed_run as t", "t.main(tmp_path)"),
        },
    )
    assert found == [
        "test_a.py:2: main called with no timer",
        "test_b.py:2: main called with no timer",
    ]


def test_an_import_of_one_function_is_read_through_the_name_it_gives(tmp_path: Path) -> None:
    source = _lines(
        "from tests.timed_run import measure_task_volume",
        "measure_task_volume(site, saved_data)",
    )
    found = _read(tmp_path, {"test_planted.py": source})
    assert found == ["test_planted.py:2: measure_task_volume called with no timer"]


def test_a_renamed_function_import_is_read_through_the_new_name(tmp_path: Path) -> None:
    source = _lines("from tests.timed_run import main as go", "go(tmp_path)")
    assert _read(tmp_path, {"test_planted.py": source}) == _FOUND_AT_LINE_TWO


def test_a_star_import_binds_every_function_of_the_set(tmp_path: Path) -> None:
    source = _lines("from tests.timed_run import *", "main(tmp_path)")
    assert _read(tmp_path, {"test_planted.py": source}) == _FOUND_AT_LINE_TWO


def test_a_relative_import_is_read_with_the_folder_as_the_tests_package(tmp_path: Path) -> None:
    source = _lines("from ..timed_run import main", "main(tmp_path)")
    found = _read(tmp_path, {"integration/test_planted.py": source})
    assert found == ["integration/test_planted.py:2: main called with no timer"]


def test_an_assignment_from_a_bound_name_is_read(tmp_path: Path) -> None:
    source = _lines("import tests.timed_run as h", "run = h.main", "run(tmp_path)")
    found = _read(tmp_path, {"test_planted.py": source})
    assert found == ["test_planted.py:3: main called with no timer"]


def test_a_fixture_that_returns_the_harness_module_is_read(tmp_path: Path) -> None:
    source = _lines(
        *_FIXTURE_OF_THE_HARNESS,
        "def test_it(runner):",
        "    runner.measure_task_volume(site, saved_data)",
    )
    found = _read(tmp_path, {"test_planted.py": source})
    assert found == ["test_planted.py:7: measure_task_volume called with no timer"]


def test_a_yield_fixture_binds_like_a_return_fixture(tmp_path: Path) -> None:
    source = _lines(
        "import importlib",
        "import pytest",
        "@pytest.fixture",
        "def runner():",
        '    yield importlib.import_module("tests.timed_run")',
        "def test_it(runner):",
        "    runner.main(tmp_path)",
    )
    found = _read(tmp_path, {"test_planted.py": source})
    assert found == ["test_planted.py:7: main called with no timer"]


def test_a_fixture_renamed_by_its_decorator_binds_under_that_name(tmp_path: Path) -> None:
    source = _lines(
        "import importlib",
        "import pytest",
        '@pytest.fixture(name="runner")',
        "def build():",
        '    return importlib.import_module("tests.timed_run")',
        "def test_it(runner):",
        "    runner.main(tmp_path)",
    )
    found = _read(tmp_path, {"test_planted.py": source})
    assert found == ["test_planted.py:7: main called with no timer"]


def test_fixtures_chain_across_modules(tmp_path: Path) -> None:
    found = _read(
        tmp_path,
        {
            "a_test.py": _lines("def test_it(runner):", "    runner.main(tmp_path)"),
            "conftest.py": _lines(
                "import importlib",
                "import pytest",
                "@pytest.fixture",
                "def runner(base):",
                "    return base",
                "@pytest.fixture",
                "def base():",
                '    return importlib.import_module("tests.timed_run")',
            ),
            "sub/conftest.py": _lines(
                "import pytest",
                "@pytest.fixture",
                "def deep(runner):",
                "    return runner",
            ),
            "sub/test_x.py": _lines("def test_it(deep):", "    deep.main(tmp_path)"),
        },
    )
    assert found == [
        "a_test.py:2: main called with no timer",
        "sub/test_x.py:2: main called with no timer",
    ]


def test_a_conftest_fixture_is_visible_to_a_module_in_a_subfolder(tmp_path: Path) -> None:
    found = _read(
        tmp_path,
        {
            "conftest.py": _lines(*_FIXTURE_OF_THE_HARNESS),
            "sub/test_x.py": _lines("def test_it(runner):", "    runner.main(tmp_path)"),
        },
    )
    assert found == ["sub/test_x.py:2: main called with no timer"]


def test_a_getattr_with_a_constant_name_is_a_harness_call(tmp_path: Path) -> None:
    source = _lines("import tests.timed_run as h", 'getattr(h, "main")(tmp_path)')
    assert _read(tmp_path, {"test_planted.py": source}) == _FOUND_AT_LINE_TWO


def test_a_function_name_built_at_run_time_is_outside_the_domain(tmp_path: Path) -> None:
    found = _read(
        tmp_path,
        _called(
            'getattr(harness, f"measure_label_{action}")(site, saved_data)',
            "harness.main(tmp_path, ticks)",
        ),
    )
    assert found == []


def test_the_trackers_own_main_is_not_a_harness_call(tmp_path: Path) -> None:
    source = _lines("import main", _IMPORT, "main.main()", "harness.main(tmp_path, ticks)")
    assert _read(tmp_path, {"test_planted.py": source}) == []


def test_a_fixture_defined_in_another_module_is_not_visible_here(tmp_path: Path) -> None:
    found = _read(
        tmp_path,
        {
            "other.py": _lines(*_FIXTURE_OF_THE_HARNESS),
            "test_x.py": _lines("def test_it(runner):", "    runner.main(tmp_path)"),
            "test_good.py": _lines(_IMPORT, "harness.main(tmp_path, ticks)"),
        },
    )
    assert found == []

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
_PACKAGE, _HARNESS_STEM = _HARNESS_NAME.split(".")
_ENTRY_FUNCTION = "main"
_TIMED_PREFIXES = ("measure_", "timed_")
_TIMER = "timer"
_CONFTEST = "conftest.py"
_THE_MODULE = "<harness module>"
_NO_MODULE_FINDING = "read no module: the folder holds no Python file"
_NO_HARNESS_CALL_FINDING = "found no harness call: no module of the folder calls the harness"

_FunctionNode = ast.FunctionDef | ast.AsyncFunctionDef
_Scope = tuple[_FunctionNode, ...]


class _Module:
    """One walked module: its path under the folder, its tree and what its names are bound to.

    A name is bound to the harness module (`_THE_MODULE`) or to one function of it, by that
    function's name. Binding is by name and ignores flow order, so a name bound to the harness
    anywhere in a module stays bound everywhere in it. That errs toward failing a call.
    """

    def __init__(self, relative: str, tree: ast.Module) -> None:
        self.relative = relative
        self.directory = tuple(relative.split("/")[:-1])
        self.tree = tree
        self.names: dict[str, str] = {}
        self.plain_import = False
        self.importlib_names: set[str] = set()
        self.import_module_names: set[str] = set()
        self.pytest_names: set[str] = set()
        self.fixture_names: set[str] = set()
        self.assignments: list[tuple[str, ast.expr, _Scope]] = []
        self.calls: list[tuple[ast.Call, _Scope]] = []
        self.fixtures: list[tuple[str, _FunctionNode, _Scope]] = []
        self.fixture_definitions: set[str] = set()
        self.fixture_bindings: dict[str, str] = {}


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


def _read_module(folder: Path, path: Path, functions: dict[str, int | None]) -> _Module:
    module = _Module(path.relative_to(folder).as_posix(), ast.parse(path.read_text("utf-8")))
    for node in ast.walk(module.tree):
        if isinstance(node, ast.Import):
            _bind_import(module, node)
        elif isinstance(node, ast.ImportFrom):
            _bind_import_from(module, node, functions)
    _collect_scopes(module)
    return module


def _bind_import(module: _Module, node: ast.Import) -> None:
    for alias in node.names:
        bound = alias.asname or alias.name
        if alias.name == _HARNESS_NAME:
            if alias.asname:
                module.names[alias.asname] = _THE_MODULE
            else:
                module.plain_import = True
        elif alias.name == "importlib":
            module.importlib_names.add(bound)
        elif alias.name == "pytest":
            module.pytest_names.add(bound)


def _bind_import_from(
    module: _Module, node: ast.ImportFrom, functions: dict[str, int | None]
) -> None:
    source = _imported_from(module, node)
    for alias in node.names:
        bound = alias.asname or alias.name
        if source == _PACKAGE and alias.name == _HARNESS_STEM:
            module.names[bound] = _THE_MODULE
        elif source == _HARNESS_NAME and alias.name == "*":
            module.names.update({name: name for name in functions})
        elif source == _HARNESS_NAME and alias.name in functions:
            module.names[bound] = alias.name
        elif source == "importlib" and alias.name == "import_module":
            module.import_module_names.add(bound)
        elif source == "pytest" and alias.name == "fixture":
            module.fixture_names.add(bound)


def _imported_from(module: _Module, node: ast.ImportFrom) -> str:
    """The dotted module a `from` import reads, a relative one with the folder as the package."""
    if node.level == 0:
        return node.module or ""
    package = (_PACKAGE, *module.directory)
    kept = package[: max(len(package) - (node.level - 1), 0)]
    return ".".join((*kept, *([node.module] if node.module else [])))


def _scoped_nodes(tree: ast.Module) -> list[tuple[ast.AST, _Scope]]:
    """Every node of the tree with the functions that enclose it, outermost first."""
    nodes: list[tuple[ast.AST, _Scope]] = []
    pending: list[tuple[ast.AST, _Scope]] = [(tree, ())]
    while pending:
        node, scope = pending.pop()
        nodes.append((node, scope))
        inner = (*scope, node) if isinstance(node, _FunctionNode) else scope
        pending.extend((child, inner) for child in reversed(list(ast.iter_child_nodes(node))))
    return nodes


def _collect_scopes(module: _Module) -> None:
    for node, scope in _scoped_nodes(module.tree):
        if isinstance(node, ast.Assign):
            targets = [target.id for target in node.targets if isinstance(target, ast.Name)]
            module.assignments.extend((name, node.value, scope) for name in targets)
        elif isinstance(node, ast.AnnAssign):
            if isinstance(node.target, ast.Name) and node.value is not None:
                module.assignments.append((node.target.id, node.value, scope))
        elif isinstance(node, _FunctionNode):
            _collect_fixture(module, node, scope)
        elif isinstance(node, ast.Call):
            module.calls.append((node, scope))


def _collect_fixture(module: _Module, function: _FunctionNode, scope: _Scope) -> None:
    for decorator in function.decorator_list:
        called = decorator.func if isinstance(decorator, ast.Call) else decorator
        if _is_fixture_decorator(called, module):
            name = _decorator_name(decorator) or function.name
            module.fixtures.append((name, function, scope))
            module.fixture_definitions.add(name)


def _is_fixture_decorator(decorator: ast.expr, module: _Module) -> bool:
    if isinstance(decorator, ast.Attribute):
        owner = decorator.value
        return decorator.attr == "fixture" and _is_name_in(owner, module.pytest_names)
    return _is_name_in(decorator, module.fixture_names)


def _is_name_in(expression: ast.expr, names: set[str]) -> bool:
    return isinstance(expression, ast.Name) and expression.id in names


def _decorator_name(decorator: ast.expr) -> str | None:
    """The constant `name=` a fixture decorator gives, if it gives one."""
    if not isinstance(decorator, ast.Call):
        return None
    for keyword in decorator.keywords:
        if keyword.arg == "name" and isinstance(keyword.value, ast.Constant):
            return str(keyword.value.value)
    return None


def _returned_values(function: _FunctionNode) -> list[ast.expr]:
    """What a function returns or yields, leaving out the functions nested inside it."""
    values: list[ast.expr] = []
    pending: list[ast.AST] = list(function.body)
    while pending:
        node = pending.pop()
        if isinstance(node, (_FunctionNode, ast.Lambda)):
            continue
        if isinstance(node, (ast.Return, ast.Yield)) and node.value is not None:
            values.append(node.value)
        pending.extend(ast.iter_child_nodes(node))
    return values


def _parameter_names(function: _FunctionNode) -> set[str]:
    arguments = function.args
    return {a.arg for a in (*arguments.posonlyargs, *arguments.args, *arguments.kwonlyargs)}


def _dotted(expression: ast.expr) -> str | None:
    if isinstance(expression, ast.Name):
        return expression.id
    if isinstance(expression, ast.Attribute):
        owner = _dotted(expression.value)
        return None if owner is None else f"{owner}.{expression.attr}"
    return None


class _Walk:
    """The modules of one folder and the harness functions, with the binding of every name."""

    def __init__(self, functions: dict[str, int | None], modules: list[_Module]) -> None:
        self.functions = functions
        self.modules = modules
        self._conftests = [m for m in modules if m.relative.rsplit("/", 1)[-1] == _CONFTEST]

    def bind_until_stable(self) -> None:
        """Grow the bindings across every module until a pass adds none, since fixtures chain."""
        previous = -1
        while previous != self._bound_count():
            previous = self._bound_count()
            for module in self.modules:
                self._bind_assignments(module)
                self._bind_fixtures(module)

    def harness_calls(self) -> list[tuple[_Module, ast.Call, str]]:
        found: list[tuple[_Module, ast.Call, str]] = []
        for module in self.modules:
            for call, scope in module.calls:
                function = self._binding(call.func, module, scope)
                if function in self.functions:
                    found.append((module, call, str(function)))
        return found

    def _bound_count(self) -> int:
        return sum(len(m.names) + len(m.fixture_bindings) for m in self.modules)

    def _bind_assignments(self, module: _Module) -> None:
        for name, value, scope in module.assignments:
            bound = None if name in module.names else self._binding(value, module, scope)
            if bound is not None:
                module.names[name] = bound

    def _bind_fixtures(self, module: _Module) -> None:
        for name, function, scope in module.fixtures:
            if name in module.fixture_bindings:
                continue
            for value in _returned_values(function):
                bound = self._binding(value, module, (*scope, function))
                if bound is not None:
                    module.fixture_bindings[name] = bound
                    break

    def _binding(self, expression: ast.expr, module: _Module, scope: _Scope) -> str | None:
        if isinstance(expression, ast.Name):
            return self._name_binding(expression.id, module, scope)
        if isinstance(expression, ast.Attribute):
            return self._attribute_binding(expression, module, scope)
        if isinstance(expression, ast.Call):
            return self._call_binding(expression, module, scope)
        return None

    def _name_binding(self, name: str, module: _Module, scope: _Scope) -> str | None:
        for function in reversed(scope):
            if name in _parameter_names(function):
                bound = self._fixture_binding(name, module, function)
                if bound is not None:
                    return bound
        return module.names.get(name)

    def _fixture_binding(
        self, name: str, module: _Module, requested_by: _FunctionNode
    ) -> str | None:
        """What the nearest fixture of this name binds: the module's own, then each conftest above.

        A fixture that takes a parameter of its own name is handed the fixture it overrides, as
        pytest hands it, so the search for that parameter starts above the module defining it.
        """
        above = [c for c in self._conftests if module.directory[: len(c.directory)] == c.directory]
        sources = [module, *sorted(above, key=lambda c: len(c.directory), reverse=True)]
        if any(f is requested_by and defined == name for defined, f, _ in module.fixtures):
            sources = [source for source in sources if source is not module]
        for source in sources:
            if name in source.fixture_definitions:
                return source.fixture_bindings.get(name)
        return None

    def _attribute_binding(self, node: ast.Attribute, module: _Module, scope: _Scope) -> str | None:
        if module.plain_import and _dotted(node) == _HARNESS_NAME:
            return _THE_MODULE
        owner = self._binding(node.value, module, scope)
        return node.attr if owner == _THE_MODULE and node.attr in self.functions else None

    def _call_binding(self, call: ast.Call, module: _Module, scope: _Scope) -> str | None:
        if _imports_the_harness(call, module):
            return _THE_MODULE
        target = call.func
        if not (isinstance(target, ast.Name) and target.id == "getattr" and len(call.args) == 2):
            return None
        owner, name = call.args
        if not (isinstance(name, ast.Constant) and name.value in self.functions):
            return None
        return str(name.value) if self._binding(owner, module, scope) == _THE_MODULE else None


def _imports_the_harness(call: ast.Call, module: _Module) -> bool:
    """Whether the call is `import_module` of the harness's name, as `importlib` spells it."""
    first = call.args[0] if call.args else None
    if not (isinstance(first, ast.Constant) and first.value == _HARNESS_NAME):
        return False
    target = call.func
    if isinstance(target, ast.Attribute):
        return target.attr == "import_module" and _is_name_in(target.value, module.importlib_names)
    return _is_name_in(target, module.import_module_names)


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
    modules = [_read_module(folder, path, functions) for path in paths]
    if not modules:
        return [_NO_MODULE_FINDING]
    walk = _Walk(functions, sorted(modules, key=lambda module: module.relative))
    walk.bind_until_stable()
    calls = walk.harness_calls()
    if not calls:
        return [_NO_HARNESS_CALL_FINDING]
    findings = sorted(
        (module.relative, call.lineno, call.col_offset, function)
        for module, call, function in calls
        if not _hands_in_timer(call, functions[function])
    )
    return [
        f"{path}:{line}: {function} called with no timer" for path, line, _, function in findings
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


_OVERRIDE_THAT_REQUESTS_THE_ONE_ABOVE = (
    "import pytest",
    "@pytest.fixture",
    "def runner(runner):",
    "    return runner",
)


def test_a_fixture_that_overrides_one_above_and_requests_it_binds_like_it(
    tmp_path: Path,
) -> None:
    found = _read(
        tmp_path,
        {
            "conftest.py": _lines(*_FIXTURE_OF_THE_HARNESS),
            "sub/conftest.py": _lines(*_OVERRIDE_THAT_REQUESTS_THE_ONE_ABOVE),
            "sub/test_x.py": _lines("def test_it(runner):", "    runner.main(tmp_path)"),
            "test_own.py": _lines(
                *_OVERRIDE_THAT_REQUESTS_THE_ONE_ABOVE,
                "def test_it(runner):",
                "    runner.main(tmp_path)",
            ),
        },
    )
    assert found == [
        "sub/test_x.py:2: main called with no timer",
        "test_own.py:6: main called with no timer",
    ]


def test_a_fixture_that_overrides_one_above_without_requesting_it_hides_it(
    tmp_path: Path,
) -> None:
    found = _read(
        tmp_path,
        {
            "conftest.py": _lines(*_FIXTURE_OF_THE_HARNESS),
            "sub/conftest.py": _lines(
                "import pytest", "@pytest.fixture", "def runner():", "    return object()"
            ),
            "sub/test_x.py": _lines("def test_it(runner):", "    runner.main(tmp_path)"),
            "test_good.py": _lines(_IMPORT, "harness.main(tmp_path, ticks)"),
        },
    )
    assert found == []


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


def test_the_trackers_own_main_imported_by_name_is_not_a_harness_call(tmp_path: Path) -> None:
    source = _lines("from main import main", _IMPORT, "main()", "harness.main(tmp_path, ticks)")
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


def test_import_module_is_read_under_each_spelling_an_import_gives_it(tmp_path: Path) -> None:
    found = _read(
        tmp_path,
        {
            "test_a.py": _lines(
                "import importlib as il",
                "import pytest",
                "@pytest.fixture",
                "def runner():",
                '    return il.import_module("tests.timed_run")',
                "def test_it(runner):",
                "    runner.main(tmp_path)",
            ),
            "test_b.py": _lines(
                "from importlib import import_module as load",
                "from pytest import fixture as pick",
                "@pick",
                "def runner():",
                '    return load("tests.timed_run")',
                "def test_it(runner):",
                "    runner.main(tmp_path)",
            ),
        },
    )
    assert found == [
        "test_a.py:7: main called with no timer",
        "test_b.py:7: main called with no timer",
    ]


def test_a_fixture_name_binds_only_inside_a_function_that_takes_it(tmp_path: Path) -> None:
    source = _lines(
        *_FIXTURE_OF_THE_HARNESS,
        "def test_with(runner):",
        "    runner.main(tmp_path, ticks)",
        "def test_without():",
        "    runner.main(tmp_path)",
    )
    assert _read(tmp_path, {"test_planted.py": source}) == []


_FORBIDDEN_IMPORTS = {"time", "datetime", "subprocess", "multiprocessing", "threading", "socket"}


def _imported_names(source: Path) -> set[str]:
    names: set[str] = set()
    for node in ast.walk(ast.parse(source.read_text(encoding="utf-8"))):
        if isinstance(node, ast.Import):
            names.update(alias.name for alias in node.names)
        elif isinstance(node, ast.ImportFrom):
            module = node.module or ""
            names.add(module)
            names.update(f"{module}.{alias.name}" for alias in node.names)
    return names


def test_no_test_in_the_suite_calls_the_harness_with_no_timer() -> None:
    """QC-48: an empty list also shows the walk found harness calls on the tree."""
    assert timerless_harness_calls(TESTS_DIRECTORY, HARNESS) == []


def test_the_walk_imports_nothing_that_reads_a_clock_or_starts_a_process() -> None:
    imported = _imported_names(Path(__file__))
    assert {name.split(".")[0] for name in imported} & _FORBIDDEN_IMPORTS == set()
    assert _HARNESS_NAME not in imported

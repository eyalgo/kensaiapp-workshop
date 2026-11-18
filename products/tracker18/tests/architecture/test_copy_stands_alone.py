"""The standing-alone test: no module of this product reaches into the old product's copy.

Checks SRS NFR-9 (a reader reaches the code that builds a feature from the requirement, so the code
stands in this product's own tree) and acceptance criterion AC-5. NFDR QC-11 is the clause. The walk
reads every Python module under the product root, the tests and the behave folder included, and
leaves out only a virtual environment at the product root, one inside the behave folder, and every
compiled-file folder. It fails on an assignment to `sys.path`, to an item or a slice of it, and on a
call of one of its methods; on a module loaded from a file path through `importlib`, each under any
name the module's imports give it; and on a string
with a part exactly the old product's name once it is split at a slash or a backslash. It names the
file and the line, and it fails when it reads no module. A test here that must spell the old
product's name builds it from parts, so that no single literal of this file is that part.
"""

from __future__ import annotations

import ast
import os
import re
from dataclasses import dataclass
from pathlib import Path

PRODUCT_ROOT = Path(__file__).resolve().parent.parent.parent
OLD_PRODUCT = "tracker" + "17"
COMPILED_FOLDER = "__pycache__"
ENVIRONMENT_FOLDER = ".venv"
BEHAVE_FOLDER = ".behave"
FILE_LOADER_NAMES = ("SourceFileLoader", "SourcelessFileLoader", "ExtensionFileLoader")
FILE_PATH_LOADING = "spec_from_file_location"
PATH_SEPARATORS = re.compile(r"[/\\]")


def python_modules(root: Path) -> list[Path]:
    """Every Python module under the root, but those in the leave-outs the module docstring lists."""
    modules = []
    for folder, subfolders, names in os.walk(root):
        here = Path(folder)
        subfolders[:] = sorted(
            name
            for name in subfolders
            if name != COMPILED_FOLDER
            and here / name
            not in (root / ENVIRONMENT_FOLDER, root / BEHAVE_FOLDER / ENVIRONMENT_FOLDER)
        )
        modules += [here / name for name in sorted(names) if name.endswith(".py")]
    return sorted(modules)


def dotted(node: ast.expr) -> str:
    """The dotted name an attribute chain spells, such as `sys.path.insert`; empty for any other node."""
    parts: list[str] = []
    while isinstance(node, ast.Attribute):
        parts.append(node.attr)
        node = node.value
    if isinstance(node, ast.Name):
        parts.append(node.id)
        return ".".join(reversed(parts))
    return ""


@dataclass(frozen=True)
class Names:
    """The names a module gives `sys.path` and the file-path loaders, its import renames included."""

    sys_path: frozenset[str]
    loaders: frozenset[str]


def names_in(tree: ast.Module) -> Names:
    """`sys.path` under every name the module's imports give it, and each loader name it imports.

    `import sys as system` spells it `system.path`; `from sys import path as search` spells it
    `search`. A loader imported under another name is called by that name.
    """
    sys_path, loaders = {"sys.path"}, set(FILE_LOADER_NAMES) | {FILE_PATH_LOADING}
    for node in ast.walk(tree):
        if isinstance(node, ast.Import):
            sys_path |= {
                f"{alias.asname}.path"
                for alias in node.names
                if alias.name == "sys" and alias.asname
            }
        if isinstance(node, ast.ImportFrom):
            for alias in node.names:
                bound = alias.asname or alias.name
                if node.module == "sys" and alias.name == "path":
                    sys_path.add(bound)
                if alias.name in loaders:
                    loaders.add(bound)
    return Names(frozenset(sys_path), frozenset(loaders))


def is_sys_path(node: ast.expr, names: Names) -> bool:
    return dotted(node) in names.sys_path


def edits_sys_path(target: ast.expr, names: Names) -> bool:
    """Whether an assignment target is `sys.path`, an item or a slice of it, or holds one."""
    if isinstance(target, (ast.Tuple, ast.List)):
        return any(edits_sys_path(element, names) for element in target.elts)
    if isinstance(target, ast.Starred):
        return edits_sys_path(target.value, names)
    if isinstance(target, ast.Subscript):
        return is_sys_path(target.value, names)
    return is_sys_path(target, names)


def assignment_targets(node: ast.AST) -> list[ast.expr]:
    if isinstance(node, ast.Assign):
        return node.targets
    if isinstance(node, (ast.AugAssign, ast.AnnAssign)):
        return [node.target]
    if isinstance(node, ast.Delete):
        return node.targets
    return []


def loads_by_file_path(call: ast.Call, names: Names) -> bool:
    """Whether the call's dotted name ends in the file-path loading function or a file loader's
    name, under any name the module imported it as."""
    return dotted(call.func).rsplit(".", 1)[-1] in names.loaders


def names_the_old_product(text: str) -> bool:
    return OLD_PRODUCT in PATH_SEPARATORS.split(text)


def findings_in(source: str) -> list[tuple[int, str]]:
    """The line and the reason of each site in a module's source that reaches into another copy."""
    tree = ast.parse(source)
    names = names_in(tree)
    found = []
    for node in ast.walk(tree):
        if any(edits_sys_path(target, names) for target in assignment_targets(node)):
            found.append((node.lineno, "assigns to sys.path"))
        if isinstance(node, ast.Call):
            if isinstance(node.func, ast.Attribute) and is_sys_path(node.func.value, names):
                found.append((node.lineno, f"calls sys.path.{node.func.attr}"))
            if loads_by_file_path(node, names):
                found.append((node.lineno, "loads a module from a file path"))
        if (
            isinstance(node, ast.Constant)
            and isinstance(node.value, str)
            and names_the_old_product(node.value)
        ):
            found.append((node.lineno, "a string names the old product as a path part"))
    return sorted(found)


def walk(root: Path) -> list[str]:
    """One line, `<file>:<line>: <reason>`, for each site; one line saying so when no module is read."""
    modules = python_modules(root)
    if not modules:
        return [f"no Python module was read under {root.name}"]
    return [
        f"{module.relative_to(root)}:{line}: {reason}"
        for module in modules
        for line, reason in findings_in(module.read_text(encoding="utf-8"))
    ]


def write(path: Path, text: str) -> Path:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding="utf-8")
    return path


def test_the_walk_passes_on_the_real_tree_itself_included() -> None:
    read = python_modules(PRODUCT_ROOT)
    assert Path(__file__).resolve() in read
    assert PRODUCT_ROOT / ".behave" / "features" / "environment.py" in read
    assert walk(PRODUCT_ROOT) == []


def test_a_sys_path_insert_in_a_conftest_fails_naming_file_and_line(tmp_path: Path) -> None:
    write(tmp_path / "tests" / "conftest.py", "import sys\n\nsys.path.insert(0, 'x')\n")
    write(
        tmp_path / "tests" / "other.py",
        "import sys\n\nsys.path[:] = []\nsys.path += ['y']\nsys.path = ['w']\nsys.path[0] = 'v'\n",
    )
    assert walk(tmp_path) == [
        "tests/conftest.py:3: calls sys.path.insert",
        "tests/other.py:3: assigns to sys.path",
        "tests/other.py:4: assigns to sys.path",
        "tests/other.py:5: assigns to sys.path",
        "tests/other.py:6: assigns to sys.path",
    ]


def test_a_sys_path_edit_or_a_file_load_under_another_name_fails(tmp_path: Path) -> None:
    write(
        tmp_path / "tests" / "conftest.py",
        "import sys as system\n"
        "from sys import path\n"
        "from sys import path as search\n"
        "from importlib.util import spec_from_file_location as locate\n"
        "from importlib import machinery as loaders\n\n"
        "system.path.insert(0, 'a')\n"
        "path.append('b')\n"
        "search[:] = []\n"
        "spec = locate('m', 'm.py')\n"
        "loader = loaders.SourceFileLoader('m', 'm.py')\n",
    )
    assert walk(tmp_path) == [
        "tests/conftest.py:7: calls sys.path.insert",
        "tests/conftest.py:8: calls sys.path.append",
        "tests/conftest.py:9: assigns to sys.path",
        "tests/conftest.py:10: loads a module from a file path",
        "tests/conftest.py:11: loads a module from a file path",
    ]


def test_loading_a_module_by_file_path_fails(tmp_path: Path) -> None:
    write(
        tmp_path / "loader.py",
        "import importlib.util\n"
        "from importlib.machinery import SourceFileLoader\n\n"
        "spec = importlib.util.spec_from_file_location('m', 'm.py')\n"
        "loader = SourceFileLoader('m', 'm.py')\n",
    )
    assert walk(tmp_path) == [
        "loader.py:4: loads a module from a file path",
        "loader.py:5: loads a module from a file path",
    ]


def test_a_string_naming_the_old_product_as_a_path_segment_fails_under_behave(
    tmp_path: Path,
) -> None:
    names = [
        f"products/{OLD_PRODUCT}/main.py",
        f"../{OLD_PRODUCT}/main.py",
        OLD_PRODUCT,
        f"..\\{OLD_PRODUCT}\\main.py",
    ]
    source = "".join(f"PATH_{number} = {name!r}\n" for number, name in enumerate(names))
    write(tmp_path / ".behave" / "features" / "steps.py", source)
    assert walk(tmp_path) == [
        f".behave/features/steps.py:{line}: a string names the old product as a path part"
        for line in range(1, len(names) + 1)
    ]


def test_a_sys_path_edit_under_the_behave_virtualenv_is_not_read(tmp_path: Path) -> None:
    write(tmp_path / "main.py", "x = 1\n")
    write(tmp_path / ".behave" / ".venv" / "lib" / "site.py", "import sys\nsys.path.append('z')\n")
    write(tmp_path / ".venv" / "site.py", "import sys\nsys.path.append('z')\n")
    write(tmp_path / "domain" / COMPILED_FOLDER / "x.py", "import sys\nsys.path.append('z')\n")
    assert [path.name for path in python_modules(tmp_path)] == ["main.py"]
    assert walk(tmp_path) == []
    write(tmp_path / ".behave" / "site.py", "import sys\nsys.path.append('z')\n")
    assert walk(tmp_path) == [".behave/site.py:2: calls sys.path.append"]


def test_a_decision_pointer_in_a_string_is_not_a_path_segment(tmp_path: Path) -> None:
    write(
        tmp_path / "note.py",
        f'"""A record: {OLD_PRODUCT}\'s ADR-0014 binds."""\nX = "{OLD_PRODUCT}\'s ADR-0014"\n',
    )
    assert walk(tmp_path) == []


def test_the_walk_fails_when_it_reads_no_module(tmp_path: Path) -> None:
    assert walk(tmp_path) == [f"no Python module was read under {tmp_path.name}"]

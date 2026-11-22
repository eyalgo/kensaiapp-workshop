"""Layer-6 walk that holds the end-to-end harness to the tracker's own loopback address.

Checks SRS NFR-11 (the end-to-end run drives each of the three browsers) and acceptance criterion
AC-2 (the suite's end-to-end layer). NFDR QC-86 is the rule: a browser opens the tracker at the
address the tracker listens on, so no module under `tests/e2e/` writes a web address with a host
other than `127.0.0.1`, imports the product's `web` part, starts the product's `main` on an
address that is not the loopback, or assigns onto `main`. The walk reads every module as a syntax
tree through the shared reader, and each case plants a copy under a temporary directory to show
the walk can fail, so a walk that read nothing would not pass.
"""

from __future__ import annotations

import ast
from collections.abc import Callable
from pathlib import Path

import pytest

from tests.conftest import Module

LOOPBACK = "127.0.0.1"
WEB_SCHEMES = ("http://", "https://")
WEB_PART = "web"
MAIN_MODULE = "main"
START = "start"


# <walk>
def _address_host(text: str) -> str | None:
    """The host a text names when it begins as a web address; None when it is not one."""
    for scheme in WEB_SCHEMES:
        if text.startswith(scheme):
            rest = text[len(scheme) :]
            return rest.split("/", 1)[0].split("?", 1)[0].split("#", 1)[0].split(":", 1)[0]
    return None


def _literal_heads(tree: ast.Module) -> list[tuple[int, str]]:
    """Each string literal, and the leading constant part of each f-string, with its line."""
    heads: list[tuple[int, str]] = []
    for node in ast.walk(tree):
        if isinstance(node, ast.Constant) and isinstance(node.value, str):
            heads.append((node.lineno, node.value))
        elif isinstance(node, ast.JoinedStr):
            first = node.values[0] if node.values else None
            if isinstance(first, ast.Constant) and isinstance(first.value, str):
                heads.append((node.lineno, first.value))
            else:
                heads.append((node.lineno, ""))
    return heads


def _imports_web(node: ast.AST) -> bool:
    if isinstance(node, ast.Import):
        return any(alias.name.split(".")[0] == WEB_PART for alias in node.names)
    if isinstance(node, ast.ImportFrom):
        return node.level == 0 and (node.module or "").split(".")[0] == WEB_PART
    return False


def _main_names(tree: ast.Module) -> tuple[set[str], set[str]]:
    """The names bound to the `main` module, and the names bound to its `start`."""
    modules: set[str] = set()
    starts: set[str] = set()
    for node in ast.walk(tree):
        if isinstance(node, ast.Import):
            modules |= {a.asname or a.name for a in node.names if a.name == MAIN_MODULE}
        elif isinstance(node, ast.ImportFrom) and node.level == 0 and node.module == MAIN_MODULE:
            starts |= {a.asname or a.name for a in node.names if a.name == START}
    return modules, starts


def _root_name(node: ast.AST) -> str | None:
    while isinstance(node, ast.Attribute):
        node = node.value
    return node.id if isinstance(node, ast.Name) else None


def _is_loopback_tuple(node: ast.AST) -> bool:
    return (
        isinstance(node, ast.Tuple)
        and bool(node.elts)
        and isinstance(node.elts[0], ast.Constant)
        and node.elts[0].value == LOOPBACK
    )


def _assignment_targets(node: ast.AST) -> list[ast.expr]:
    if isinstance(node, ast.Assign):
        return list(node.targets)
    if isinstance(node, (ast.AugAssign, ast.AnnAssign)):
        return [node.target]
    return []


def _main_findings(tree: ast.Module) -> list[tuple[int, str]]:
    modules, starts = _main_names(tree)
    found: list[tuple[int, str]] = []
    for node in ast.walk(tree):
        for target in _assignment_targets(node):
            if isinstance(target, ast.Attribute) and _root_name(target) in modules:
                found.append((node.lineno, "assigns onto main"))
        if not isinstance(node, ast.Call):
            continue
        func = node.func
        if (
            isinstance(func, ast.Name)
            and func.id == "setattr"
            and node.args
            and _root_name(node.args[0]) in modules
        ):
            found.append((node.lineno, "calls setattr on main"))
        starts_main = (
            isinstance(func, ast.Attribute)
            and func.attr == START
            and _root_name(func.value) in modules
        ) or (isinstance(func, ast.Name) and func.id in starts)
        if starts_main and not (node.args and _is_loopback_tuple(node.args[0])):
            found.append(
                (node.lineno, f"starts main on an address that is not ({LOOPBACK!r}, ...)")
            )
    return found


def findings(modules: list[Module]) -> list[str]:
    """One finding for each way a module under `tests/e2e/` leaves the loopback or the harness."""
    found: list[str] = []
    for module in modules:
        place = module.path.as_posix()
        for line, text in _literal_heads(module.tree):
            host = _address_host(text)
            if host is not None and host != LOOPBACK:
                found.append(f"{place}:{line}: names a web address with host {host!r}")
        found += [
            f"{place}:{node.lineno}: imports the web part"
            for node in ast.walk(module.tree)
            if _imports_web(node)
        ]
        found += [f"{place}:{line}: {why}" for line, why in _main_findings(module.tree)]
    return found


# </walk>


def planted(end_to_end_walk_of: Callable, root: Path, source: str) -> list[str]:
    target = root / "tests" / "e2e" / "planted.py"
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text(source, encoding="utf-8")
    return findings(end_to_end_walk_of(root).modules())


def test_the_harness_as_it_stands_passes(end_to_end_walk_of: Callable) -> None:
    assert findings(end_to_end_walk_of().modules()) == []


def test_a_planted_localhost_address_fails(end_to_end_walk_of: Callable, tmp_path: Path) -> None:
    assert planted(end_to_end_walk_of, tmp_path, 'ADDRESS = "http://localhost:8018/"\n')
    assert planted(end_to_end_walk_of, tmp_path, 'ADDRESS = "https://0.0.0.0/"\n')


def test_a_planted_loopback_address_passes(end_to_end_walk_of: Callable, tmp_path: Path) -> None:
    assert planted(end_to_end_walk_of, tmp_path, 'ADDRESS = "http://127.0.0.1:8018/"\n') == []


def test_a_planted_docstring_naming_another_host_fails(
    end_to_end_walk_of: Callable, tmp_path: Path
) -> None:
    assert planted(end_to_end_walk_of, tmp_path, '"""http://example.org/ is where it opens."""\n')


def test_a_planted_f_string_address_with_another_host_fails(
    end_to_end_walk_of: Callable, tmp_path: Path
) -> None:
    source = 'port = 1\nADDRESS = f"http://localhost:{port}/"\n'
    assert planted(end_to_end_walk_of, tmp_path, source)


def test_a_planted_f_string_address_whose_host_is_a_name_fails(
    end_to_end_walk_of: Callable, tmp_path: Path
) -> None:
    source = 'host = "localhost"\nADDRESS = f"http://{host}/"\n'
    assert planted(end_to_end_walk_of, tmp_path, source)


def test_a_planted_f_string_address_on_the_loopback_passes(
    end_to_end_walk_of: Callable, tmp_path: Path
) -> None:
    source = 'port = 1\nADDRESS = f"http://127.0.0.1:{port}/"\n'
    assert planted(end_to_end_walk_of, tmp_path, source) == []


def test_a_planted_start_on_another_host_fails(
    end_to_end_walk_of: Callable, tmp_path: Path
) -> None:
    source = 'import main\nmain.start(("0.0.0.0", 0), None)\n'
    assert planted(end_to_end_walk_of, tmp_path, source)


def test_a_planted_start_on_a_name_instead_of_a_tuple_fails(
    end_to_end_walk_of: Callable, tmp_path: Path
) -> None:
    source = "import main\naddress = ('127.0.0.1', 0)\nmain.start(address, None)\n"
    assert planted(end_to_end_walk_of, tmp_path, source)


def test_a_planted_start_on_loopback_port_zero_passes(
    end_to_end_walk_of: Callable, tmp_path: Path
) -> None:
    source = 'import main\nmain.start(("127.0.0.1", 0), None)\n'
    assert planted(end_to_end_walk_of, tmp_path, source) == []


def test_a_planted_start_through_an_alias_of_main_is_read(
    end_to_end_walk_of: Callable, tmp_path: Path
) -> None:
    aliased = 'import main as tracker\ntracker.start(("0.0.0.0", 0), None)\n'
    imported = 'from main import start\nstart(("0.0.0.0", 0), None)\n'
    assert planted(end_to_end_walk_of, tmp_path, aliased)
    assert planted(end_to_end_walk_of, tmp_path, imported)


def test_a_planted_import_from_web_fails(end_to_end_walk_of: Callable, tmp_path: Path) -> None:
    assert planted(end_to_end_walk_of, tmp_path, "import web\n")
    assert planted(end_to_end_walk_of, tmp_path, "from web import site\n")
    assert planted(end_to_end_walk_of, tmp_path, "import web.site\n")


def test_a_planted_assignment_or_setattr_onto_main_fails(
    end_to_end_walk_of: Callable, tmp_path: Path
) -> None:
    assert planted(end_to_end_walk_of, tmp_path, 'import main\nmain.ADDRESS = ("x", 1)\n')
    assert planted(end_to_end_walk_of, tmp_path, 'import main\nsetattr(main, "ADDRESS", 1)\n')
    assert planted(end_to_end_walk_of, tmp_path, "import main as tracker\ntracker.start = None\n")


def test_a_folder_with_no_module_fails(end_to_end_walk_of: Callable, tmp_path: Path) -> None:
    (tmp_path / "tests" / "e2e").mkdir(parents=True)
    with pytest.raises(AssertionError):
        findings(end_to_end_walk_of(tmp_path).modules())

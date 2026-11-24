"""Layer-6 walk that holds the end-to-end harness to no skip, keyed to any browser.

Checks SRS NFR-11 (the end-to-end run drives each of the three browsers) and acceptance criterion
AC-2 (the suite's end-to-end layer). NFDR QC-82 is the rule: a leg whose browser cannot start
fails and does not skip, so no module under `tests/e2e/` skips or marks as an expected failure a
test, a leg or a parameter, and no test runs its body more than once in a run. The rerun rule
refuses six kinds, each with its file and line: a `flaky` marker, a `repeat` marker, a
`pytest_plugins` entry naming pytest-rerunfailures or pytest-repeat, a `-p` argument naming either,
a `--reruns` argument and a `--count` argument. Every end-to-end test runs once for each leg, so any skip counts as
keyed to a browser, and nothing is let through: all three legs run on every machine. The walk
reads every module as a syntax tree through the shared reader, and each case plants a copy under a
temporary directory to show the walk can fail.
"""

from __future__ import annotations

import ast
import re
from collections.abc import Callable
from itertools import pairwise
from pathlib import Path

import pytest

from tests.conftest import Module

SKIPPING_NAMES = ("skip", "skipif", "xfail", "importorskip", "flaky")
RERUN_PLUGINS = ("rerunfailures", "repeat")
RERUN_OPTIONS = ("--reruns", "--count")
_PLUGIN_OPTION = re.compile(r"^-p\s*(\S+)$")


# <walk>
def _marks_of_a_parameter(call: ast.Call) -> bool:
    func = call.func
    named_param = isinstance(func, ast.Attribute) and func.attr == "param"
    named_param = named_param or (isinstance(func, ast.Name) and func.id == "param")
    return named_param and any(keyword.arg == "marks" for keyword in call.keywords)


def _names_rerun_plugin(text: object) -> bool:
    """True when the text is a name of pytest-rerunfailures or pytest-repeat."""
    if not isinstance(text, str):
        return False
    return text.lower().replace("-", "_").removeprefix("pytest_") in RERUN_PLUGINS


def _is_repeat_marker(node: ast.AST) -> bool:
    """`repeat` as an attribute of a `mark`, so `itertools.repeat` is no finding."""
    if not (isinstance(node, ast.Attribute) and node.attr == "repeat"):
        return False
    owner = node.value
    return (isinstance(owner, ast.Attribute) and owner.attr == "mark") or (
        isinstance(owner, ast.Name) and owner.id == "mark"
    )


def _string_of(node: ast.AST) -> str | None:
    if isinstance(node, ast.Constant) and isinstance(node.value, str):
        return node.value
    return None


def _assigned_names(node: ast.AST) -> list[str]:
    targets = node.targets if isinstance(node, ast.Assign) else [getattr(node, "target", None)]
    return [target.id for target in targets if isinstance(target, ast.Name)]


def _plugins_assignment_names_a_rerun_plugin(node: ast.AST) -> bool:
    if not isinstance(node, ast.Assign | ast.AnnAssign | ast.AugAssign):
        return False
    if "pytest_plugins" not in _assigned_names(node) or node.value is None:
        return False
    return any(_names_rerun_plugin(_string_of(part)) for part in ast.walk(node.value))


def _rerun_finding(node: ast.AST) -> str | None:
    """What in this node runs a test again, or None."""
    if _is_repeat_marker(node):
        return "uses a repeat marker"
    if _plugins_assignment_names_a_rerun_plugin(node):
        return "names a rerun plugin in pytest_plugins"
    if isinstance(node, ast.List | ast.Tuple):
        return _dash_p_pair(node.elts)
    if isinstance(node, ast.Call):
        return _dash_p_pair(node.args)
    text = _string_of(node)
    if text is None:
        return None
    joined = _PLUGIN_OPTION.match(text)
    if joined is not None and _names_rerun_plugin(joined.group(1)):
        return "loads a rerun plugin with -p"
    if text.startswith(RERUN_OPTIONS):
        return f"passes {text.split('=')[0]}"
    return None


def _dash_p_pair(elements: list[ast.expr]) -> str | None:
    for current, following in pairwise(elements):
        if _string_of(current) == "-p" and _names_rerun_plugin(_string_of(following)):
            return "loads a rerun plugin with -p"
    return None


def findings(modules: list[Module]) -> list[str]:
    """One finding for each skip, rerun, expected failure or marked parameter under `tests/e2e/`."""
    found: list[str] = []
    for module in modules:
        place = module.path.as_posix()
        for node in ast.walk(module.tree):
            rerun = _rerun_finding(node)
            if rerun is not None:
                found.append(f"{place}:{getattr(node, 'lineno', 0)}: {rerun}")
            if isinstance(node, ast.Attribute) and node.attr in SKIPPING_NAMES:
                found.append(f"{place}:{node.lineno}: uses {node.attr}")
            elif isinstance(node, ast.Name) and node.id in SKIPPING_NAMES:
                found.append(f"{place}:{node.lineno}: uses {node.id}")
            elif isinstance(node, ast.Call) and _marks_of_a_parameter(node):
                found.append(f"{place}:{node.lineno}: marks a parameter")
    return found


# </walk>


def planted(end_to_end_walk_of: Callable, root: Path, source: str) -> list[str]:
    target = root / "tests" / "e2e" / "planted.py"
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text(source, encoding="utf-8")
    return findings(end_to_end_walk_of(root).modules())


def test_the_harness_as_it_stands_passes(end_to_end_walk_of: Callable) -> None:
    assert findings(end_to_end_walk_of().modules()) == []


def test_a_planted_skipif_keyed_to_firefox_fails(
    end_to_end_walk_of: Callable, tmp_path: Path
) -> None:
    source = (
        "import pytest\n\n"
        '@pytest.mark.skipif(BROWSER == "Firefox", reason="not here")\n'
        "def test_x():\n    pass\n"
    )
    assert planted(end_to_end_walk_of, tmp_path, source)


def test_a_planted_pytest_skip_call_fails(end_to_end_walk_of: Callable, tmp_path: Path) -> None:
    source = 'import pytest\n\ndef test_x():\n    pytest.skip("no browser")\n'
    assert planted(end_to_end_walk_of, tmp_path, source)


def test_a_planted_skip_marker_and_an_imported_skip_fail(
    end_to_end_walk_of: Callable, tmp_path: Path
) -> None:
    marker = "import pytest\n\n@pytest.mark.skip\ndef test_x():\n    pass\n"
    imported = 'from pytest import skip\n\ndef test_x():\n    skip("no browser")\n'
    assert planted(end_to_end_walk_of, tmp_path, marker)
    assert planted(end_to_end_walk_of, tmp_path, imported)


def test_a_planted_xfail_fails(end_to_end_walk_of: Callable, tmp_path: Path) -> None:
    source = "import pytest\n\n@pytest.mark.xfail\ndef test_x():\n    pass\n"
    assert planted(end_to_end_walk_of, tmp_path, source)


def test_a_planted_param_with_a_skip_mark_fails(
    end_to_end_walk_of: Callable, tmp_path: Path
) -> None:
    source = (
        "import pytest\n\n"
        '@pytest.mark.parametrize("leg", [pytest.param("Safari", marks=pytest.mark.skip)])\n'
        "def test_x(leg):\n    pass\n"
    )
    assert planted(end_to_end_walk_of, tmp_path, source)


def test_a_planted_skipif_of_safari_off_macos_fails(
    end_to_end_walk_of: Callable, tmp_path: Path
) -> None:
    """No skip is let through, the one that named a Mac only included."""
    source = (
        "import sys\nimport pytest\n\n"
        '@pytest.mark.skipif(LEG == "Safari" and sys.platform != "darwin", reason="a Mac only")\n'
        "def test_x():\n    pass\n"
    )
    assert planted(end_to_end_walk_of, tmp_path, source)


@pytest.mark.parametrize(
    "condition",
    [
        pytest.param(
            'LEG != "Safari" and sys.platform == "darwin"', id="every-leg-but-safari-on-a-mac"
        ),
        pytest.param('LEG == "Safari" or sys.platform != "darwin"', id="every-leg-off-a-mac"),
    ],
)
def test_a_planted_skip_that_is_not_keyed_to_a_platform_fails(
    end_to_end_walk_of: Callable, tmp_path: Path, condition: str
) -> None:
    """A skip is a finding whatever its condition names, a platform or a leg."""
    source = (
        "import sys\nimport pytest\n\n"
        f'@pytest.mark.skipif({condition}, reason="not wanted")\n'
        "def test_x():\n    pass\n"
    )
    assert planted(end_to_end_walk_of, tmp_path, source)


def test_a_planted_skip_naming_safari_but_no_platform_check_fails(
    end_to_end_walk_of: Callable, tmp_path: Path
) -> None:
    """A skip keyed to a leg alone is a finding, as every skip is."""
    source = (
        "import pytest\n\n"
        '@pytest.mark.skipif(LEG == "Safari", reason="not wanted")\n'
        "def test_x():\n    pass\n"
    )
    assert planted(end_to_end_walk_of, tmp_path, source)


def test_a_folder_with_no_module_fails(end_to_end_walk_of: Callable, tmp_path: Path) -> None:
    (tmp_path / "tests" / "e2e").mkdir(parents=True)
    with pytest.raises(AssertionError):
        findings(end_to_end_walk_of(tmp_path).modules())


@pytest.mark.parametrize("marker", ["flaky(reruns=2)", "repeat(3)"])
@pytest.mark.parametrize("placement", ["test", "class", "module"])
def test_a_planted_rerun_or_repeat_marker_fails_on_a_test_a_class_and_a_module(
    end_to_end_walk_of: Callable, tmp_path: Path, marker: str, placement: str
) -> None:
    sources = {
        "test": f"import pytest\n\n@pytest.mark.{marker}\ndef test_x():\n    pass\n",
        "class": f"import pytest\n\n@pytest.mark.{marker}\nclass TestX:\n    pass\n",
        "module": f"import pytest\n\npytestmark = pytest.mark.{marker}\n",
    }
    assert planted(end_to_end_walk_of, tmp_path, sources[placement])


@pytest.mark.parametrize("plugin", ["pytest_rerunfailures", "pytest_repeat"])
def test_a_planted_pytest_plugins_naming_a_rerun_or_repeat_plugin_fails(
    end_to_end_walk_of: Callable, tmp_path: Path, plugin: str
) -> None:
    assert planted(end_to_end_walk_of, tmp_path, f'pytest_plugins = ["{plugin}"]\n')


@pytest.mark.parametrize(
    "argument",
    [
        pytest.param('["-p", "rerunfailures"]', id="a-list"),
        pytest.param('"-p repeat"', id="one-string-with-a-space"),
        pytest.param('"-prerunfailures"', id="one-string-joined"),
        pytest.param('run("-p", "pytest_repeat")', id="call-arguments"),
        pytest.param('("-p", "pytest-rerunfailures")', id="a-tuple"),
    ],
)
def test_a_planted_dash_p_argument_naming_either_plugin_fails(
    end_to_end_walk_of: Callable, tmp_path: Path, argument: str
) -> None:
    assert planted(end_to_end_walk_of, tmp_path, f"ARGUMENTS = {argument}\n")


def test_a_planted_reruns_argument_fails(end_to_end_walk_of: Callable, tmp_path: Path) -> None:
    assert planted(end_to_end_walk_of, tmp_path, 'ARGUMENT = "--reruns=2"\n')


@pytest.mark.parametrize("arguments", ['["--count", "3"]', '"--count=3"'])
def test_a_planted_count_argument_fails(
    end_to_end_walk_of: Callable, tmp_path: Path, arguments: str
) -> None:
    assert planted(end_to_end_walk_of, tmp_path, f"ARGUMENTS = {arguments}\n")


@pytest.mark.parametrize(
    "name",
    [
        "pytest-rerunfailures",
        "pytest_rerunfailures",
        "rerunfailures",
        "pytest-repeat",
        "pytest_repeat",
        "repeat",
    ],
)
def test_a_plugin_is_named_by_its_distribution_import_or_entry_point_name(
    end_to_end_walk_of: Callable, tmp_path: Path, name: str
) -> None:
    assert planted(end_to_end_walk_of, tmp_path, f'pytest_plugins = ["{name}"]\n')


def test_itertools_repeat_is_no_finding(end_to_end_walk_of: Callable, tmp_path: Path) -> None:
    source = "import itertools\n\nTHREE = list(itertools.repeat(1, 3))\n"
    assert planted(end_to_end_walk_of, tmp_path, source) == []


@pytest.mark.parametrize(
    "source",
    [
        pytest.param('pytest_plugins = ["tests.e2e.releases"]\n', id="a-harness-plugin"),
        pytest.param('ARGUMENTS = ["-p", "no:cacheprovider"]\n', id="another-plugin-option"),
        pytest.param('ARGUMENT = "-v"\n', id="verbose"),
    ],
)
def test_an_unrelated_plugin_or_option_is_no_finding(
    end_to_end_walk_of: Callable, tmp_path: Path, source: str
) -> None:
    assert planted(end_to_end_walk_of, tmp_path, source) == []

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

from collections.abc import Callable
from pathlib import Path

import pytest

LOOPBACK = "127.0.0.1"
WEB_SCHEMES = ("http://", "https://")
WEB_PART = "web"
MAIN_MODULE = "main"
START = "start"


def findings(modules):
    raise NotImplementedError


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

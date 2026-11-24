"""Layer-6 proof of the reader the five end-to-end walks share: every module under `tests/e2e/`.

Checks SRS NFR-11 (the end-to-end run drives each of the three browsers) and acceptance criterion
AC-2 (the suite's end-to-end layer). NFDR QC-74, QC-76, QC-82, QC-86, QC-88 and QC-89 each have a
walk over the end-to-end folder, and each reads the folder through this one reader, so a root with
no module to read fails the walk that asked and cannot pass by finding nothing. Each case builds a
root under a temporary directory and hands it to the reader, so the reader is shown to read what is
planted, to skip the compiled-file folders, and to fail on an empty or missing folder.
"""

from __future__ import annotations

import ast
from collections.abc import Callable
from pathlib import Path

import pytest

END_TO_END_PART = "e2e"


def plant(root: Path, relative: str, source: str = "value = 1\n") -> None:
    target = root / "tests" / "e2e" / relative
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text(source, encoding="utf-8")


def test_the_reader_returns_every_module_under_the_end_to_end_folder_of_the_root(
    end_to_end_walk_of: Callable, tmp_path: Path
) -> None:
    plant(tmp_path, "top.py", "first = 1\n")
    plant(tmp_path, "inner/deeper.py", "second = 2\n")
    found = {module.path: module for module in end_to_end_walk_of(tmp_path).modules()}
    assert sorted(found) == [Path("tests/e2e/inner/deeper.py"), Path("tests/e2e/top.py")]
    assert all(module.part == END_TO_END_PART for module in found.values())
    assert ast.unparse(found[Path("tests/e2e/top.py")].tree) == "first = 1"


def test_the_reader_skips_compiled_file_folders(
    end_to_end_walk_of: Callable, tmp_path: Path
) -> None:
    plant(tmp_path, "real.py")
    plant(tmp_path, "__pycache__/compiled.py")
    found = [module.path for module in end_to_end_walk_of(tmp_path).modules()]
    assert found == [Path("tests/e2e/real.py")]


def test_the_reader_fails_when_the_folder_holds_no_module(
    end_to_end_walk_of: Callable, tmp_path: Path
) -> None:
    (tmp_path / "tests" / "e2e").mkdir(parents=True)
    with pytest.raises(AssertionError, match="no module"):
        end_to_end_walk_of(tmp_path).modules()
    with pytest.raises(AssertionError, match="no module"):
        end_to_end_walk_of(tmp_path / "no-such-root").modules()


def test_a_folder_holding_only_compiled_file_folders_fails(
    end_to_end_walk_of: Callable, tmp_path: Path
) -> None:
    plant(tmp_path, "__pycache__/compiled.py")
    with pytest.raises(AssertionError, match="no module"):
        end_to_end_walk_of(tmp_path).modules()


def test_the_default_root_is_the_product_itself(end_to_end_walk_of: Callable) -> None:
    paths = [module.path for module in end_to_end_walk_of().modules()]
    assert Path("tests/e2e/failures.py") in paths

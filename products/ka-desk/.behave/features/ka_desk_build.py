"""The test build of ADR-0009 and QC-28, made once in a Behave run: what
`cargo build -p ka-desk-app --features test-bridge` makes, run from the product's folder, after the
web package's own dependencies are installed when they are not. `features/ka_desk.py` starts it for
each scenario, and its docstring is the contract with the build. When the build fails, every
scenario that opens ka-desk fails on it, with cargo's own words.
"""

from __future__ import annotations

import json
import subprocess
from dataclasses import dataclass
from pathlib import Path

# features/ -> .behave/ -> the product's folder, the one that holds Cargo.toml.
PRODUCT_FOLDER = Path(__file__).resolve().parent.parent.parent
TEST_BUILD_FEATURE = "test-bridge"
APP_PACKAGE = "ka-desk-app"
BUILD_TIMEOUT_SECONDS = 60 * 60
INSTALL_TIMEOUT_SECONDS = 15 * 60


@dataclass
class _Build:
    executable: Path | None = None
    failure: str | None = None


_build: _Build | None = None


def _run(command: list[str], timeout: int) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        command,
        cwd=PRODUCT_FOLDER,
        stdin=subprocess.DEVNULL,
        capture_output=True,
        text=True,
        timeout=timeout,
        check=False,
    )


def _executable_from(cargo_output: str) -> Path | None:
    for line in cargo_output.splitlines():
        try:
            message = json.loads(line)
        except ValueError:
            continue
        if message.get("reason") != "compiler-artifact":
            continue
        target = message.get("target", {})
        if target.get("name") == APP_PACKAGE and "bin" in target.get("kind", []):
            executable = message.get("executable")
            if executable:
                return Path(executable)
    return None


def test_build() -> Path:
    """The test build's program, built once in the Behave run. Raises AssertionError, with cargo's
    own words, when it cannot be built."""
    global _build
    if _build is None:
        _build = _Build()
        try:
            if not (PRODUCT_FOLDER / "web" / "node_modules").is_dir():
                installed = _run(
                    ["pnpm", "--dir", "web", "install", "--frozen-lockfile"],
                    INSTALL_TIMEOUT_SECONDS,
                )
                if installed.returncode != 0:
                    _build.failure = (
                        "pnpm --dir web install --frozen-lockfile failed "
                        f"(status {installed.returncode}):\n{installed.stdout}\n{installed.stderr}"
                    )
            if _build.failure is None:
                built = _run(
                    [
                        "cargo",
                        "build",
                        "-p",
                        APP_PACKAGE,
                        "--features",
                        TEST_BUILD_FEATURE,
                        "--message-format=json-render-diagnostics",
                    ],
                    BUILD_TIMEOUT_SECONDS,
                )
                if built.returncode != 0:
                    _build.failure = (
                        f"cargo build -p {APP_PACKAGE} --features {TEST_BUILD_FEATURE} failed "
                        f"(status {built.returncode}):\n{built.stderr[-4000:]}"
                    )
                else:
                    _build.executable = _executable_from(built.stdout)
                    if _build.executable is None:
                        _build.failure = (
                            f"cargo build -p {APP_PACKAGE} --features {TEST_BUILD_FEATURE} "
                            f"reported no {APP_PACKAGE} executable."
                        )
        except (OSError, subprocess.TimeoutExpired) as error:
            _build.failure = f"The test build could not be made: {error}"
    if _build.failure is not None:
        raise AssertionError(_build.failure)
    assert _build.executable is not None
    return _build.executable

"""Atomic repository checks. Callers choose the checkout, environment and ordering."""

import os
import shutil
import subprocess
import sys
from pathlib import Path
from typing import Final

PYTHON_OVERRIDE: Final = "BORING_LINTER_CHECK_PYTHON"
PATH: Final = "PATH"
EMPTY: Final = ""
RUFF: Final = "ruff"
PYRIGHT: Final = "pyright"
RUFF_OVERRIDE: Final = "BORING_LINTER_CHECK_RUFF"
TEST_RUFF: Final = "BORING_LINTER_TEST_RUFF"
TEST_RUNNER: Final = "BORING_LINTER_TEST_RUNNER"
INSTALL_HELP: Final = "Install scripts/check-requirements.txt in the check environment."
CARGO: Final = "cargo"
TEST: Final = "test"
FMT: Final = "fmt"
LOCKED: Final = "--locked"
CLIPPY: Final = "clippy"
ALL_TARGETS: Final = "--all-targets"
END_OPTIONS: Final = "--"
DENY: Final = "-D"
WARNINGS: Final = "warnings"
FORCE_WARN: Final = "--force-warn"
NESTING: Final = "clippy::excessive_nesting"
COLLECT: Final = "clippy::needless_collect"
MODULE: Final = "-m"
UNITTEST: Final = "unittest"
DISCOVER: Final = "discover"
START: Final = "-s"
SCRIPTS_DIR: Final = "scripts"
PATTERN: Final = "-p"
TEST_FILES: Final = "test_*.py"
TARGET: Final = "--test"
TYPES: Final = "check_python_types"
PYTHON_SCRIPTS: Final = "check_python_scripts"
ENGINEERING: Final = "check_engineering_scripts"
SCRIPT_EDGES: Final = "check_scripts_adversarial"
EARLY_EDGES: Final = "check_early_adversarial"
IGNORED: Final = "--ignored"
FORMAT: Final = "format"
CHECK_FLAG: Final = "--check"
CHECK: Final = "check"
EXIT_ZERO: Final = "--exit-zero"
CURRENT: Final = "."
RUN: Final = "run"
CHECK_SCRIPTS: Final = "check-python-scripts"
RUFF_FLAG: Final = "--ruff"
NATIVE_POLICY: Final = "scripts/check_native_policy.py"
# boring:reason[24] Share one explicit script inventory across Ruff, Pyright and the linter.
SCRIPTS: Final = [
    "scripts/main.py",
    "scripts/workflows.py",
    "scripts/checks.py",
    "scripts/installation.py",
    "scripts/test_workflows.py",
    "scripts/check.py",
    "scripts/gate.py",
    "scripts/review.py",
    "scripts/test_review.py",
    "scripts/test_gate.py",
    "tests/cli/test_support_for_analyzer.py",
    NATIVE_POLICY,
    "scripts/publish_version.py",
    "scripts/test_publish_version.py",
    "scripts/test_check_native_policy.py",
]


def interpreter() -> str:
    """Preserve the interpreter selected for project tooling."""
    return os.environ.get(PYTHON_OVERRIDE) or sys.executable


def tool(name: str) -> str:
    """Find tools beside the selected Python before searching the inherited PATH."""
    directory: str = str(Path(interpreter()).parent)
    search: str = directory + os.pathsep + os.environ.get(PATH, EMPTY)
    executable: str | None = shutil.which(name, path=search)
    # All entry points should explain how to install missing checks.
    if executable is None:
        # Missing tools are execution failures, even in a developer hook.
        raise SystemExit(INSTALL_HELP)
    return executable


def run(root: Path, env: dict[str, str], *command: str) -> None:
    """Stop verification at the first failing subprocess."""
    subprocess.run(command, cwd=root, env=env, check=True)


def test_native_python(
    root: Path, env: dict[str, str], installed_linter: Path | None
) -> None:
    ruff: str = tool(RUFF)
    test_env: dict[str, str] = env.copy()
    test_env[TEST_RUFF] = ruff
    # Release verification must exercise the binary from the downloaded archive.
    if installed_linter is not None:
        # Resolve it before Cargo changes the working directory for tests.
        test_env[TEST_RUNNER] = str(installed_linter.resolve(strict=True))

    # These integration cases require a real Ruff executable.
    run(
        root,
        test_env,
        CARGO,
        TEST,
        LOCKED,
        TARGET,
        TYPES,
        TARGET,
        PYTHON_SCRIPTS,
        TARGET,
        ENGINEERING,
        TARGET,
        SCRIPT_EDGES,
        TARGET,
        EARLY_EDGES,
        END_OPTIONS,
        IGNORED,
    )


def check_rust_format(root: Path, env: dict[str, str]) -> None:
    run(root, env, CARGO, FMT, CHECK_FLAG)


def test_rust(root: Path, env: dict[str, str]) -> None:
    run(root, env, CARGO, TEST, LOCKED)


def check_clippy(root: Path, env: dict[str, str]) -> None:
    run(
        root,
        env,
        CARGO,
        CLIPPY,
        LOCKED,
        ALL_TARGETS,
        END_OPTIONS,
        DENY,
        WARNINGS,
        FORCE_WARN,
        NESTING,
        FORCE_WARN,
        COLLECT,
    )


def test_python(root: Path, env: dict[str, str]) -> None:
    run(
        root,
        env,
        interpreter(),
        MODULE,
        UNITTEST,
        DISCOVER,
        START,
        SCRIPTS_DIR,
        PATTERN,
        TEST_FILES,
    )


def check_python_format(root: Path, env: dict[str, str]) -> None:
    run(root, env, tool(RUFF), FORMAT, CHECK_FLAG, *SCRIPTS)


def check_python_types(root: Path, env: dict[str, str]) -> None:
    run(root, env, tool(PYRIGHT), *SCRIPTS)


def check_native_policy(root: Path, env: dict[str, str]) -> None:
    run(root, env, interpreter(), NATIVE_POLICY, RUFF_FLAG, tool(RUFF))


def check_ruff(root: Path, env: dict[str, str]) -> None:
    ruff: str = env.get(RUFF_OVERRIDE) or tool(RUFF)
    run(root, env, ruff, CHECK, EXIT_ZERO, CURRENT)


def check_scripts(root: Path, env: dict[str, str]) -> None:
    run(
        root,
        env,
        CARGO,
        RUN,
        LOCKED,
        END_OPTIONS,
        CHECK_SCRIPTS,
        RUFF_FLAG,
        tool(RUFF),
        *SCRIPTS,
    )


# Only these integration targets require rust-analyzer with rust-src.
# boring:reason[24] Cargo accepts all six targets in a single fixed argument list.
ANALYZER_TARGETS: Final = [
    TARGET,
    "check_rust_owner_modules",
    TARGET,
    "check_rust_crate_structure",
    TARGET,
    "check_source_adversarial",
    TARGET,
    "check_database_tests",
    TARGET,
    "check_rule_46",
    TARGET,
    "check_rule_94",
]


def test_analyzer(root: Path, env: dict[str, str]) -> None:
    run(root, env, CARGO, TEST, LOCKED, *ANALYZER_TARGETS, END_OPTIONS, IGNORED)


PIP: Final = "pip"
INSTALL: Final = "install"
REQUIREMENTS: Final = "scripts/check-requirements.txt"
REQUIREMENT: Final = "-r"
RUSTUP: Final = "rustup"
TOOLCHAIN: Final = "toolchain"
VERSION: Final = "1.92"
PROFILE: Final = "--profile"
MINIMAL: Final = "minimal"
COMPONENT: Final = "--component"
COMPONENTS: Final = "rustfmt,clippy,rust-analyzer,rust-src"


def install_python_tools(root: Path, env: dict[str, str]) -> None:
    run(root, env, interpreter(), MODULE, PIP, INSTALL, REQUIREMENT, REQUIREMENTS)


def install_rust_tools(root: Path, env: dict[str, str], components: str) -> None:
    run(
        root,
        env,
        RUSTUP,
        TOOLCHAIN,
        INSTALL,
        VERSION,
        PROFILE,
        MINIMAL,
        COMPONENT,
        components,
    )

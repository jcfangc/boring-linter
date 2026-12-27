"""Run repository verification from CI, a local shell, or the opt-in Git hook."""

import argparse
import os
import shutil
import subprocess
import sys
from pathlib import Path
from typing import Final

ROOT: Final = Path(__file__).resolve().parent.parent
PATH: Final = "PATH"
EMPTY: Final = ""
RUFF: Final = "ruff"
PYRIGHT: Final = "pyright"
RUFF_OVERRIDE: Final = "BORING_LINTER_CHECK_RUFF"
TEST_RUFF: Final = "BORING_LINTER_TEST_RUFF"
TEST_RUNNER: Final = "BORING_LINTER_TEST_RUNNER"
INSTALL_HELP: Final = "Install scripts/check-requirements.txt in the check environment."
INSTALLED: Final = "--installed-linter"
INSTALLED_HELP: Final = (
    "Run the native Python regression tests against an installed binary."
)
SOURCE: Final = "--source"
SOURCE_HELP: Final = "Repository checkout to test."
PRE_COMMIT: Final = "--pre-commit"
HOOK_HELP: Final = "Run the local Ruff and Clippy checks after the index gate."
STORE_TRUE: Final = "store_true"
ENTRY: Final = "__main__"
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
    "scripts/check.py",
    "scripts/gate.py",
    "scripts/test_gate.py",
    "tests/cli/test_support_for_analyzer.py",
    NATIVE_POLICY,
    "scripts/publish_version.py",
    "scripts/test_publish_version.py",
    "scripts/test_check_native_policy.py",
]


def tool(name: str) -> str:
    """Find tools beside the selected Python before searching the inherited PATH."""
    directory: str = str(Path(sys.executable).parent)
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


def native_python_checks(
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
    # Source verification runs once per checkout, independently of release archives.
    if installed_linter is None:
        # Use one inventory so format, type and annotation checks cover identical files.
        pyright: str = tool(PYRIGHT)
        run(root, env, ruff, FORMAT, CHECK_FLAG, *SCRIPTS)
        run(root, env, pyright, *SCRIPTS)
        run(root, env, sys.executable, NATIVE_POLICY, RUFF_FLAG, ruff)
        run(root, env, ruff, CHECK, EXIT_ZERO, *SCRIPTS)
        run(
            root,
            env,
            CARGO,
            RUN,
            LOCKED,
            END_OPTIONS,
            CHECK_SCRIPTS,
            RUFF_FLAG,
            ruff,
            *SCRIPTS,
        )


def source_checks(root: Path, env: dict[str, str]) -> None:
    """Check formatting, Rust regressions, Clippy policy and Python unit tests."""
    run(root, env, CARGO, FMT, CHECK_FLAG)
    run(root, env, CARGO, TEST, LOCKED)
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
    run(
        root,
        env,
        sys.executable,
        MODULE,
        UNITTEST,
        DISCOVER,
        START,
        SCRIPTS_DIR,
        PATTERN,
        TEST_FILES,
    )


def main() -> None:
    parser: argparse.ArgumentParser = argparse.ArgumentParser()
    modes: argparse._MutuallyExclusiveGroup = parser.add_mutually_exclusive_group()
    modes.add_argument(INSTALLED, type=Path, help=INSTALLED_HELP)
    modes.add_argument(PRE_COMMIT, action=STORE_TRUE, help=HOOK_HELP)
    parser.add_argument(SOURCE, type=Path, default=ROOT, help=SOURCE_HELP)
    args: argparse.Namespace = parser.parse_args()
    root: Path = args.source.resolve(strict=True)
    env: dict[str, str] = os.environ.copy()
    env.pop(TEST_RUNNER, None)
    # The commit hook already checked the isolated index with the full linter.
    if args.pre_commit:
        # Keep the existing working-copy feedback alongside that strict gate.
        ruff: str = env.get(RUFF_OVERRIDE) or tool(RUFF)
        run(root, env, ruff, CHECK, EXIT_ZERO, CURRENT)
        run(root, env, CARGO, CLIPPY, LOCKED, ALL_TARGETS)
        return
    # An installed binary needs its own integration checks, not another source build.
    if args.installed_linter is None:
        # Push and CI share the full verification sequence.
        source_checks(root, env)
    native_python_checks(root, env, args.installed_linter)


# Allow test imports without starting Cargo.
if __name__ == ENTRY:
    main()

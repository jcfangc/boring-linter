"""Run repository verification from CI, a local shell, or the opt-in Git hook."""

import argparse
import os
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def native_python_checks(
    root: Path, env: dict[str, str], installed_linter: Path | None
) -> None:
    python = Path(sys.executable)
    tool_path = os.pathsep.join((str(python.parent), os.environ.get("PATH", "")))
    ruff = shutil.which("ruff", path=tool_path)
    pyright = shutil.which("pyright", path=tool_path)
    if ruff is None or pyright is None:
        raise SystemExit(
            "Install scripts/check-requirements.txt in the check environment."
        )

    test_env = env | {
        "BORING_LINTER_TEST_RUFF": ruff,
        "BORING_LINTER_TEST_PYTHON": str(python),
        "BORING_LINTER_TEST_PYRIGHT": pyright,
    }
    if installed_linter is not None:
        test_env["BORING_LINTER_TEST_RUNNER"] = str(
            installed_linter.resolve(strict=True)
        )

    subprocess.run(
        [
            "cargo",
            "test",
            "--locked",
            "--test",
            "check_python_types",
            "--test",
            "check_python_tests",
            "--test",
            "check_python_scripts",
            "--",
            "--ignored",
        ],
        cwd=root,
        env=test_env,
        check=True,
    )
    if installed_linter is None:
        subprocess.run(
            [
                "cargo",
                "run",
                "--locked",
                "--",
                "check-python-scripts",
                "--ruff",
                ruff,
                "--pyright",
                pyright,
                "scripts/check.py",
                "scripts/publish_version.py",
                "scripts/test_publish_version.py",
            ],
            cwd=root,
            env=env,
            check=True,
        )


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument(
        "--installed-linter",
        type=Path,
        help="Run the native Python regression tests against an installed binary.",
    )
    parser.add_argument(
        "--source", type=Path, default=ROOT, help="Repository checkout to test."
    )
    args = parser.parse_args()
    root = args.source.resolve(strict=True)
    env = os.environ.copy()
    env.pop("BORING_LINTER_TEST_RUNNER", None)
    if args.installed_linter is None:
        for command in (
            ["cargo", "fmt", "--check"],
            ["cargo", "test", "--locked"],
            ["cargo", "clippy", "--locked", "--all-targets", "--", "-D", "warnings"],
            [
                "cargo",
                "run",
                "--locked",
                "--",
                "check-github-release-needs",
                ".github/workflows/ci-release.yml",
                "--release-job",
                "github-release",
                "--requires-step",
                "validate:repository-checks",
            ],
            [
                sys.executable,
                "-m",
                "unittest",
                "discover",
                "-s",
                "scripts",
                "-p",
                "test_*.py",
            ],
        ):
            subprocess.run(command, cwd=root, env=env, check=True)
    native_python_checks(root, env, args.installed_linter)


if __name__ == "__main__":
    main()

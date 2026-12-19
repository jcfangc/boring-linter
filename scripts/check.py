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
    if ruff is None:
        raise SystemExit(
            "Install scripts/check-requirements.txt in the check environment."
        )

    test_env = env | {
        "BORING_LINTER_TEST_RUFF": ruff,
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
            "check_python_scripts",
            "--test",
            "check_engineering_scripts",
            "--test",
            "check_scripts_adversarial",
            "--test",
            "check_early_adversarial",
            "--",
            "--ignored",
        ],
        cwd=root,
        env=test_env,
        check=True,
    )
    if installed_linter is None:
        pyright = shutil.which("pyright", path=tool_path)
        if pyright is None:
            raise SystemExit(
                "Install scripts/check-requirements.txt in the check environment."
            )
        scripts = [
            "scripts/check.py",
            "scripts/check_native_policy.py",
            "scripts/publish_version.py",
            "scripts/test_publish_version.py",
            "scripts/test_check_native_policy.py",
        ]
        subprocess.run(
            [ruff, "format", "--check", *scripts], cwd=root, env=env, check=True
        )
        subprocess.run([pyright, *scripts], cwd=root, env=env, check=True)
        subprocess.run(
            [sys.executable, "scripts/check_native_policy.py", "--ruff", ruff],
            cwd=root,
            env=env,
            check=True,
        )
        subprocess.run(
            [ruff, "check", "--exit-zero", *scripts], cwd=root, env=env, check=True
        )
        subprocess.run(
            [
                "cargo",
                "run",
                "--locked",
                "--",
                "check-python-scripts",
                "--ruff",
                ruff,
                *scripts,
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
            [
                "cargo",
                "clippy",
                "--locked",
                "--all-targets",
                "--",
                "-D",
                "warnings",
                "--force-warn",
                "clippy::excessive_nesting",
                "--force-warn",
                "clippy::needless_collect",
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

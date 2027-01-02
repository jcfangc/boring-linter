"""Compose checks and delivery using plain Python calls."""

import os
import sys
from contextlib import chdir
from pathlib import Path
from typing import Final

import checks
import gate
import review
import installation
import publish_version

API: Final = "GITHUB_API_URL"
REPO: Final = "GITHUB_REPOSITORY"
SHA: Final = "GITHUB_SHA"
TOKEN: Final = "GH_TOKEN"
RUNNER_TEMP: Final = "RUNNER_TEMP"
PREFIX: Final = "linter-install"
ROOT: Final = Path(__file__).resolve().parent.parent
PINNED: Final = "release-source"
RELEASE_TAG: Final = "BORING_LINTER_VERSION"
MISMATCH: Final = "Pinned checkout does not match the requested release"


def clean_environment() -> dict[str, str]:
    env: dict[str, str] = publish_version.verification_env()
    env.pop(checks.TEST_RUNNER, None)
    return env


def prepare(root: Path, components: str) -> None:
    env: dict[str, str] = clean_environment()
    checks.install_rust_tools(root, env, components)
    checks.install_python_tools(root, env)


def preflight(root: Path) -> None:
    env: dict[str, str] = clean_environment()
    checks.check_ruff(root, env)
    checks.check_clippy(root, env)


def repository(root: Path) -> None:
    env: dict[str, str] = clean_environment()
    preflight(root)
    checks.check_rust_format(root, env)
    checks.check_python_format(root, env)
    checks.check_python_types(root, env)
    checks.check_native_policy(root, env)
    checks.check_scripts(root, env)
    checks.test_rust(root, env)
    checks.test_python(root, env)
    checks.test_native_python(root, env, None)


def pre_commit() -> None:
    gate.check_snapshot(gate.INDEX, sys.stdin)
    preflight(ROOT)


def pre_push() -> None:
    # boring:reason[24] Preserve one immutable record per pushed ref for history and tree checks.
    lines: list[str] = sys.stdin.readlines()
    # Validate every history even when two branch tips share one tree.
    for line in lines:
        # Parse the entire record before validating either endpoint.
        review.record(line)
    gate.check_snapshot(gate.PUSH, lines)
    repository(ROOT)


def ci(bootstrap: bool) -> None:
    # Only disposable runners opt into toolchain installation.
    if bootstrap:
        # Local invocations reuse the developer's environment.
        prepare(ROOT, checks.COMPONENTS)
    review.pull_request()
    gate.check_snapshot(gate.CI, sys.stdin)
    repository(ROOT)
    checks.test_analyzer(ROOT, clean_environment())


def verify_installed(root: Path, binary: Path) -> None:
    checks.test_native_python(root, clean_environment(), binary)


def release(bootstrap: bool) -> None:
    source: Path = (ROOT / PINNED).resolve(strict=True)
    tag: str = os.environ[RELEASE_TAG]
    # Build and test exactly the source selected by the independent pin job.
    with chdir(source):
        # Never use the triggering commit's manifest for a resumed release.
        if publish_version.version() != tag:
            # Reject a mismatched tag before mutating any release state.
            raise RuntimeError(MISMATCH)
        # Keep local reruns from modifying the developer toolchain.
        if bootstrap:
            # The release checks require Clippy but not rust-analyzer.
            prepare(source, checks.CLIPPY)
        publish_version.deliver(publish_version.RELEASE)
    url: str = f"{os.environ[API]}/repos/{os.environ[REPO]}/contents/{installation.INSTALLER}?ref={os.environ[SHA]}"
    installer: bytes = installation.fetch_installer(
        url, os.environ[TOKEN], (ROOT / installation.INSTALLER).read_bytes()
    )
    directory: Path = Path(os.environ[RUNNER_TEMP]) / PREFIX
    binary: Path = installation.install(installer, directory, tag, os.environ.copy())
    installation.verify_version(binary, tag, clean_environment())
    installation.verify_version(
        binary.with_name(installation.ALIAS), tag, clean_environment()
    )
    verify_installed(source, binary)


def native() -> None:
    publish_version.native_package()

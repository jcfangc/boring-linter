"""Fetch the exact installer, then verify both installed command names."""

import subprocess
from pathlib import Path
from typing import Final

INSTALLER: Final = "scripts/install.sh"
CURL: Final = "curl"
FLAGS: Final = "-fsSL"
HEADER: Final = "-H"
STDIN: Final = "@-"
ACCEPT: Final = "Accept: application/vnd.github.raw+json"
DIR: Final = "BORING_LINTER_INSTALL_DIR"
VERSION: Final = "BORING_LINTER_VERSION"
BINARY: Final = "boring-linter"
ALIAS: Final = "boring"
BASH: Final = "bash"
VERSION_FLAG: Final = "--version"
TAG_PREFIX: Final = "v"
INVALID: Final = "Downloaded installer differs from the checked-out script"


def fetch_installer(url: str, token: str, expected: bytes) -> bytes:
    # boring:reason[24] curl takes a fixed argument list and reads the token from stdin.
    command: list[str] = [CURL, FLAGS, HEADER, STDIN, HEADER, ACCEPT, url]
    payload: bytes = subprocess.run(
        command,
        input=f"Authorization: Bearer {token}\n".encode(),
        stdout=subprocess.PIPE,
        check=True,
    ).stdout
    # Refuse an installer that differs from the reviewed checkout.
    if payload != expected:
        # No downloaded script may execute before byte comparison.
        raise RuntimeError(INVALID)
    return payload


def install(payload: bytes, directory: Path, tag: str, env: dict[str, str]) -> Path:
    directory.mkdir()
    child: dict[str, str] = env.copy()
    child[DIR] = str(directory)
    child[VERSION] = tag
    subprocess.run(BASH, input=payload, env=child, check=True)
    return directory / BINARY


def verify_version(binary: Path, tag: str, env: dict[str, str]) -> None:
    expected: str = f"{BINARY} {tag.removeprefix(TAG_PREFIX)}"
    # boring:reason[24] Run one executable with the fixed version flag.
    command: list[str] = [str(binary), VERSION_FLAG]
    actual: str = subprocess.check_output(command, env=env, text=True).strip()
    # A zero exit code alone does not establish the pinned version.
    if actual != expected:
        # Include both values so an unexpected installed version is actionable.
        raise RuntimeError(f"Expected {expected}, received {actual}")

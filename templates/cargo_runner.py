#!/usr/bin/env python3
"""Provision one disposable PostgreSQL server per Cargo database test binary."""

import os
import secrets
import signal
import subprocess
import sys
import time
from collections.abc import Iterator
from contextlib import contextmanager
from pathlib import Path
from tempfile import TemporaryDirectory
from types import FrameType

IMAGE: str = "docker.io/library/postgres:17.12-alpine3.24"


def suite_source(path: Path) -> bool:
    # Cargo also accepts single-file integration targets.
    if path.name in ("databases.rs", "migrations.rs") and path.parent.name == "tests":
        return True
    # Workspace prefixes and nested test support modules share the same suite root.
    for parent in path.parents:
        # Match entire components so databases_extra is an ordinary suite.
        if parent.name in ("databases", "migrations") and parent.parent.name == "tests":
            return True
    return False


def database_target(binary: Path) -> bool:
    # Cargo run uses the final executable outside deps.
    if binary.parent.name != "deps":
        return False
    info: Path = binary.with_suffix(".d")
    # Avoid accidentally running a test with an ambient URL after dep-info was lost.
    if not info.is_file():
        raise RuntimeError(f"Missing Cargo dependency information: {info}")
    # Rustc emits one empty make rule per source dependency.
    for line in info.read_text(encoding="utf-8").splitlines():
        # Skip build targets, environment metadata and generated non-Rust files.
        if (
            line.endswith(".rs:")
            and not line.startswith("#")
            and suite_source(Path(line[:-1]))
        ):
            return True
    return False


def podman(*args: str) -> str:
    return subprocess.run(
        ["podman", *args], text=True, stdout=subprocess.PIPE, check=True, timeout=30
    ).stdout.strip()


def wait_ready(container: str) -> None:
    deadline: float = time.monotonic() + 45
    # A TCP check excludes the image's temporary socket-only bootstrap server.
    while time.monotonic() < deadline:
        ready: subprocess.CompletedProcess[bytes] = subprocess.run(
            [
                "podman",
                "exec",
                container,
                "pg_isready",
                "-h",
                "127.0.0.1",
                "-U",
                "postgres",
            ],
            check=False,
            stdout=subprocess.DEVNULL,
            timeout=10,
        )
        # PostgreSQL can now accept the SQLx administrator connection.
        if ready.returncode == 0:
            return
        time.sleep(0.25)
    raise TimeoutError("PostgreSQL did not become ready within 45 seconds")


def remove_owned(cid: Path, failed: bool) -> None:
    # The ID file belongs exclusively to this invocation, including failed starts.
    if not cid.is_file():
        return
    try:
        podman("rm", "--ignore", "--force", "--volumes", cid.read_text().strip())
    except (OSError, subprocess.SubprocessError) as error:
        print(f"PostgreSQL cleanup failed: {error}", file=sys.stderr)
        # Cleanup errors matter but must not replace an earlier failure.
        if not failed:
            raise


def start(cid: Path, password: str) -> str:
    # Keep the password out of process arguments and expose only a loopback port.
    subprocess.run(
        [
            "podman",
            "run",
            "--detach",
            "--rm",
            "--cidfile",
            str(cid),
            "--env",
            "POSTGRES_PASSWORD",
            "--tmpfs",
            "/var/lib/postgresql/data:rw",
            "--publish",
            "127.0.0.1::5432",
            IMAGE,
        ],
        env={**os.environ, "POSTGRES_PASSWORD": password},
        stdout=subprocess.DEVNULL,
        check=True,
        timeout=300,
    )
    container: str = cid.read_text().strip()
    wait_ready(container)
    address: str = podman("port", container, "5432/tcp")
    host, _, port = address.partition(":")
    # Never send credentials to an unexpected endpoint.
    if host != "127.0.0.1" or not port.isdecimal():
        raise RuntimeError("Expected one local PostgreSQL port")
    return f"postgres://postgres:{password}@{address}/postgres"


@contextmanager
def server() -> Iterator[str]:
    supplied: str | None = os.environ.get("BORING_TEST_DATABASE_URL")
    # Reuse only an explicitly provided test service. The runner does not own it.
    if supplied:
        yield supplied
        return
    with TemporaryDirectory(prefix="boring-postgres-") as folder:
        cid: Path = Path(folder) / "container.id"
        try:
            yield start(cid, secrets.token_hex(24))
        finally:
            remove_owned(cid, sys.exc_info()[0] is not None)


def terminate(number: int, _frame: FrameType | None) -> None:
    raise SystemExit(128 + number)


def main() -> None:
    args: list[str] = sys.argv[1:]
    # Preserve the original process and arguments for non-database targets.
    if not database_target(Path(args[0])):
        os.execvp(args[0], args)
    signal.signal(signal.SIGTERM, terminate)
    with server() as url:
        status: int = subprocess.run(
            args, env={**os.environ, "DATABASE_URL": url}, check=False
        ).returncode
        # Translate child signals to shell exit codes before final cleanup.
        if status < 0:
            raise SystemExit(128 - status)
        # Propagate a failing test through the context manager.
        if status:
            raise SystemExit(status)


# Importing this module should never start an external process.
if __name__ == "__main__":
    main()

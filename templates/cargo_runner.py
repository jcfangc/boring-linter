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
from typing import Final
from tempfile import TemporaryDirectory
from types import FrameType

ENTRY: Final = "__main__"
DEPS: Final = "deps"
DEP_INFO: Final = ".d"
READY_TIMEOUT: Final = 45
NOT_READY: Final = "PostgreSQL did not become ready within 45 seconds"
PORT: Final = "port"
POSTGRES_PORT: Final = "5432/tcp"
SEPARATOR: Final = ":"
SUPPLIED: Final = "BORING_TEST_DATABASE_URL"
TESTS: Final = "tests"
SUCCESS: Final = 0
POLL_INTERVAL: Final = 0.25
REMOVE: Final = "rm"
IGNORE: Final = "--ignore"
FORCE: Final = "--force"
VOLUMES: Final = "--volumes"
PODMAN: Final = "podman"
RUN: Final = "run"
DETACH: Final = "--detach"
AUTO_REMOVE: Final = "--rm"
CIDFILE: Final = "--cidfile"
ENV: Final = "--env"
PASSWORD: Final = "POSTGRES_PASSWORD"
TMPFS: Final = "--tmpfs"
DATA_VOLUME: Final = "/var/lib/postgresql/data:rw"
PUBLISH: Final = "--publish"
LOOPBACK_PORT: Final = "127.0.0.1::5432"
START_TIMEOUT: Final = 300
LOOPBACK: Final = "127.0.0.1"
INVALID_ADDRESS: Final = "Expected one local PostgreSQL port"
CID_NAME: Final = "container.id"
SIGNAL_BASE: Final = 128
FIRST_ARG: Final = 1
DATABASE_FILE: Final = "databases.rs"
MIGRATION_FILE: Final = "migrations.rs"
SOURCE_RULE: Final = ".rs:"
EXEC: Final = "exec"
READY: Final = "pg_isready"
HOST: Final = "-h"
USER: Final = "-U"
POSTGRES: Final = "postgres"
PROBE_TIMEOUT: Final = 10
PREFIX: Final = "boring-postgres-"
DATABASES: Final = "databases"
MIGRATIONS: Final = "migrations"
UTF8: Final = "utf-8"
COMMENT: Final = "#"
COMMAND_TIMEOUT: Final = 30
PASSWORD_BYTES: Final = 24
DATABASE_URL: Final = "DATABASE_URL"

EXECUTABLE_INDEX: Final = 0
EXCEPTION_TYPE: Final = 0
IMAGE: Final = "docker.io/library/postgres:17.12-alpine3.24"


def suite_root(parent: Path) -> bool:
    return parent.parent.name == TESTS and (
        parent.name == DATABASES or parent.name == MIGRATIONS
    )


def suite_source(path: Path) -> bool:
    # Cargo also accepts single-file integration targets.
    if path.parent.name == TESTS and (
        path.name == DATABASE_FILE or path.name == MIGRATION_FILE
    ):
        # A standalone test file has no suite directory to match.
        return True
    return any(map(suite_root, path.parents))


def suite_dependency(line: str) -> bool:
    return (
        line.endswith(SOURCE_RULE)
        and not line.startswith(COMMENT)
        and suite_source(Path(line.removesuffix(SEPARATOR)))
    )


def database_target(binary: Path) -> bool:
    # Cargo run uses the final executable outside deps.
    if binary.parent.name != DEPS:
        # Leave application launches independent of Podman.
        return False
    info: Path = binary.with_suffix(DEP_INFO)
    # Avoid accidentally running a test with an ambient URL after dep-info was lost.
    if not info.is_file():
        # The executable hash alone cannot identify the test suite.
        raise RuntimeError(f"Missing Cargo dependency information: {info}")
    # Rustc emits one empty make rule per source dependency.
    return any(map(suite_dependency, info.read_text(encoding=UTF8).splitlines()))


def podman(*args: str) -> str:
    # boring:reason[24] subprocess needs a complete argv with the executable prepended.
    command: list[str] = [PODMAN, *args]
    return subprocess.run(
        command, text=True, stdout=subprocess.PIPE, check=True, timeout=COMMAND_TIMEOUT
    ).stdout.strip()


def wait_ready(container: str) -> None:
    # boring:reason[24] Reuse the same argument vector across readiness attempts.
    command: list[str] = [
        PODMAN,
        EXEC,
        container,
        READY,
        HOST,
        LOOPBACK,
        USER,
        POSTGRES,
    ]
    deadline: float = time.monotonic() + READY_TIMEOUT
    # A TCP check excludes the image's temporary socket-only bootstrap server.
    while time.monotonic() < deadline:
        # Connect over loopback inside the container before publishing its URL.
        ready: subprocess.CompletedProcess[bytes] = subprocess.run(
            command,
            check=False,
            stdout=subprocess.DEVNULL,
            timeout=PROBE_TIMEOUT,
        )
        # PostgreSQL can now accept the SQLx administrator connection.
        # boring:reason[25] A successful probe must stop retries before the next sleep.
        if ready.returncode == SUCCESS:
            # Return control to the test as soon as TCP is ready.
            return
        time.sleep(POLL_INTERVAL)
    raise TimeoutError(NOT_READY)


def remove_owned(cid: Path, failed: bool) -> None:
    # The ID file belongs exclusively to this invocation, including failed starts.
    if not cid.is_file():
        # Podman may have failed before assigning a container ID.
        return
    try:
        # Remove anonymous volumes along with the disposable database.
        podman(REMOVE, IGNORE, FORCE, VOLUMES, cid.read_text().strip())
    except OSError as error:
        # The ID file or Podman executable may be inaccessible.
        report_cleanup(error, failed)
    except subprocess.SubprocessError as error:
        # Podman may time out or reject the removal.
        report_cleanup(error, failed)


def report_cleanup(error: OSError | subprocess.SubprocessError, failed: bool) -> None:
    print(f"PostgreSQL cleanup failed: {error}", file=sys.stderr)
    # Cleanup errors must not replace an earlier failure.
    if not failed:
        # Fail an otherwise successful test if it leaked resources.
        raise error


def start(cid: Path, password: str) -> str:
    # Keep the password out of process arguments and expose only a loopback port.
    env: dict[str, str] = os.environ.copy()
    env[PASSWORD] = password
    # boring:reason[24] Podman requires a single argv including this run’s unique CID path.
    command: list[str] = [
        PODMAN,
        RUN,
        DETACH,
        AUTO_REMOVE,
        CIDFILE,
        str(cid),
        ENV,
        PASSWORD,
        TMPFS,
        DATA_VOLUME,
        PUBLISH,
        LOOPBACK_PORT,
        IMAGE,
    ]
    subprocess.run(
        command,
        env=env,
        stdout=subprocess.DEVNULL,
        check=True,
        timeout=START_TIMEOUT,
    )
    container: str = cid.read_text().strip()
    wait_ready(container)
    address: str = podman(PORT, container, POSTGRES_PORT)
    endpoint: str = LOOPBACK + SEPARATOR
    port: str = address.removeprefix(endpoint)
    # Never send credentials to an unexpected endpoint.
    if not address.startswith(endpoint) or not port.isascii() or not port.isdecimal():
        # Reject multiple port mappings before interpolating credentials.
        raise RuntimeError(INVALID_ADDRESS)
    return f"postgres://postgres:{password}@{address}/postgres"


@contextmanager
def server() -> Iterator[str]:
    supplied: str | None = os.environ.get(SUPPLIED)
    # Reuse only an explicitly provided test service. The runner does not own it.
    if supplied:
        # The caller retains responsibility for service cleanup.
        yield supplied
        return
    with TemporaryDirectory(prefix=PREFIX) as folder:
        # Concurrent test binaries must have separate ID files.
        cid: Path = Path(folder) / CID_NAME
        try:
            # Generate a fresh password for this container only.
            yield start(cid, secrets.token_hex(PASSWORD_BYTES))
        finally:
            # Preserve the original failure if cleanup fails too.
            remove_owned(cid, sys.exc_info()[EXCEPTION_TYPE] is not None)


def terminate(number: int, _frame: FrameType | None) -> None:
    raise SystemExit(SIGNAL_BASE + number)


def main() -> None:
    args: list[str] = sys.argv[FIRST_ARG:]
    # Preserve the original process and arguments for non-database targets.
    if not database_target(Path(args[EXECUTABLE_INDEX])):
        # Replace the runner so signals go directly to the executable.
        os.execvp(args[EXECUTABLE_INDEX], args)
    signal.signal(signal.SIGTERM, terminate)
    with server() as url:
        # Limit the URL override to this test process.
        env: dict[str, str] = os.environ.copy()
        env[DATABASE_URL] = url
        status: int = subprocess.run(args, env=env, check=False).returncode
        # Translate child signals to shell exit codes before final cleanup.
        if status < SUCCESS:
            # Python represents signal termination with a negative status.
            raise SystemExit(SIGNAL_BASE - status)
        # Propagate a failing test through the context manager.
        if status:
            # Mark the test as failed before attempting container removal.
            raise SystemExit(status)


# Importing this module should never start an external process.
if __name__ == ENTRY:
    main()

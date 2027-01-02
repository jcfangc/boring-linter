"""Check the Git tree being delivered, including its own linter and lock file."""

import argparse
import hashlib
import stat
import os
import subprocess
import sys
import tempfile
from collections.abc import Callable, Iterable
from pathlib import Path
from typing import Final

ROOT: Path = Path(__file__).resolve().parent.parent
CREATE_TEXT: Final = "x"
GIT: Final = "git"
NO_REPLACEMENTS: Final = "--no-replace-objects"
REV_PARSE: Final = "rev-parse"
VERIFY: Final = "--verify"
TREE_SUFFIX: Final = "^{tree}"
HEAD_TREE: Final = "HEAD^{tree}"
WRITE_TREE: Final = "write-tree"
LOCAL_ENV: Final = "--local-env-vars"
ABSOLUTE_PATH: Final = "--path-format=absolute"
GIT_PATH: Final = "--git-path"
OBJECTS: Final = "objects"
OBJECT_FORMAT: Final = "--show-object-format"
FORMAT_OPTION: Final = "--object-format="
ALTERNATES: Final = ".git/objects/info/alternates"
INIT: Final = "init"
QUIET: Final = "-q"
READ_TREE: Final = "read-tree"
RESET: Final = "--reset"
UPDATE_WORKTREE: Final = "-u"
UPDATE_REF: Final = "update-ref"
FOR_EACH_REF: Final = "for-each-ref"
REF_FORMAT: Final = "--format=%(refname)"
REMOTE_MAIN: Final = "refs/remotes/origin/main"
LOCAL_MAIN: Final = "refs/heads/main"
TARGET_ENV: Final = "CARGO_TARGET_DIR"
TARGET: Final = "target"
CARGO: Final = "cargo"
RUN: Final = "run"
LOCKED: Final = "--locked"
CARGO_QUIET: Final = "--quiet"
END_OPTIONS: Final = "--"
CHECK: Final = "check"
PREFIX: Final = "boring-gate-"
UTF8: Final = "utf-8"
LF: Final = "\n"
PUSH_FIELDS: Final = 4
LOCAL_OID: Final = 1
ZERO: Final = "0"
BAD_PUSH: Final = "Expected four fields from Git pre-push"
MODE: Final = "mode"
INDEX: Final = "index"
PUSH: Final = "push"
CI: Final = "ci"

# boring:reason[24] argparse reuses this fixed choice list to validate input and render usage.
MODES: Final = [INDEX, PUSH, CI]
ENTRY: Final = "__main__"
EXECUTION_ERROR: Final = 2


def git(*args: str) -> str:
    """Resolve objects in the invoking checkout, respecting any alternate index."""
    # boring:reason[24] subprocess needs one argv containing the executable and Git arguments.
    command: list[str] = [GIT, NO_REPLACEMENTS, *args]
    return subprocess.run(
        command, cwd=ROOT, check=True, capture_output=True, text=True
    ).stdout.strip()


def outgoing_tree(line: str) -> str | None:
    """Resolve the local object from a single pre-push record."""
    fields: list[str] = line.split()
    # Reject truncated input before using a positional field as the object ID.
    if len(fields) != PUSH_FIELDS:
        # Malformed records must block the push, including deletion attempts.
        raise ValueError(BAD_PUSH)
    local: str = fields[LOCAL_OID]
    # A deletion has an all-zero local object ID and delivers no tree.
    if not local.strip(ZERO):
        # Never substitute the remote object for a deleted branch.
        return None
    return git(REV_PARSE, VERIFY, local + TREE_SUFFIX)


def push_trees(lines: Iterable[str]) -> set[str]:
    """Deduplicate branch and tag tips that point to identical content."""
    # boring:reason[24] Keep one tree ID per distinct outgoing snapshot to avoid duplicate full checks.
    return set(filter(None, map(outgoing_tree, lines)))


def copy_baseline(ref: str, run: Callable[..., None]) -> None:
    """Make the original migration baseline visible in the temporary checkout."""
    # A new repository may have neither a local nor a remote main branch.
    if git(FOR_EACH_REF, REF_FORMAT, ref) == ref:
        # Resolve the ref in the original repository before updating the isolated one.
        commit: str = git(REV_PARSE, ref)
        run(GIT, UPDATE_REF, ref, commit)


CONFIG_GLOBAL: Final = "GIT_CONFIG_GLOBAL"
CONFIG_SYSTEM: Final = "GIT_CONFIG_NOSYSTEM"
CONFIG_ENV: Final = "GIT_CONFIG_"
DISABLE: Final = "1"
INDEX_RECORDS: Final = "ls-files"
STAGE_FLAG: Final = "--stage"
TERMINATED: Final = "-z"
NUL: Final = b"\x00"
TAB: Final = b"\t"
BLOB: Final = b"blob "
BINARY_READ: Final = "rb"
INVALID_TREE: Final = "checkout conversion changed a Git blob"
# boring:reason[24] The gate accepts only the two regular Git blob modes.
MODES_REGULAR: Final = {b"100644", b"100755"}


def verify_checkout(root: Path, env: dict[str, str], algorithm: str) -> None:
    # Git's NUL delimiter preserves tabs and embedded newlines in path names.
    # boring:reason[24] The fixed Git command has one option per index property.
    command: list[str] = [GIT, NO_REPLACEMENTS, INDEX_RECORDS, STAGE_FLAG, TERMINATED]
    records: bytes = subprocess.check_output(command, cwd=root, env=env)
    # Only the raw filesystem bytes are authoritative after checkout.
    for entry in filter(None, records.split(NUL)):
        # Reject a changed mode or byte stream before any Cargo operation.
        verify_blob(root, entry, algorithm)


def verify_blob(root: Path, entry: bytes, algorithm: str) -> None:
    header: bytes
    name: bytes
    # boring:reason[26] Git separates a fixed stage header from the unescaped path.
    header, _, name = entry.partition(TAB)
    mode: bytes
    expected: bytes
    # boring:reason[26] Git supplies exactly mode, object ID and stage.
    mode, expected, _ = header.split()
    # Submodules and symlinks have no ordinary source payload.
    if mode not in MODES_REGULAR:
        # The linter excludes these entry types during discovery.
        return
    path: Path = root / os.fsdecode(name)
    info: os.stat_result = path.lstat()
    # Refuse a substituted link before opening the selected file.
    if not stat.S_ISREG(info.st_mode):
        # The tree promised regular bytes.
        raise RuntimeError(INVALID_TREE)
    digest: hashlib._Hash = hashlib.new(algorithm)
    digest.update(BLOB + str(info.st_size).encode() + NUL)
    with path.open(BINARY_READ) as source:
        # Hash the actual checkout without Git's clean or text conversion filters.
        hashlib.file_digest(source, lambda: digest)
    # The expected ID belongs to the index populated by read-tree.
    if digest.hexdigest().encode() != expected:
        # Keep file contents out of the diagnostic.
        raise RuntimeError(f"{INVALID_TREE}: {name!r}")


EMPTY_NAME: Final = ""


def check_tree(
    tree: str, target: str = EMPTY_NAME, case: str = EMPTY_NAME, failing: bool = False
) -> None:
    # Hooks can export an alternate index. Resolve the tree before isolating Git.
    env: dict[str, str] = os.environ.copy()
    # Nested Git commands must never update the original checkout.
    for key in git(REV_PARSE, LOCAL_ENV).splitlines():
        # Remove only Git-local variables so the selected toolchain remains available.
        env.pop(key, None)
    # boring:reason[24] Sorting snapshots only the injected keys before removing them from the environment.
    for key in sorted(filter(lambda name: name.startswith(CONFIG_ENV), env)):
        # Strip command-scoped overrides before supplying the isolated settings.
        env.pop(key)
    env[CONFIG_GLOBAL] = os.devnull
    env[CONFIG_SYSTEM] = DISABLE
    env.setdefault(TARGET_ENV, str(ROOT / TARGET))
    objects: str = git(REV_PARSE, ABSOLUTE_PATH, GIT_PATH, OBJECTS)
    with tempfile.TemporaryDirectory(prefix=PREFIX) as directory:
        # Keep the independent index and working files under the cleanup guard.
        root: Path = Path(directory)

        # Pin every invocation to the temporary checkout and sanitized environment.
        def run(*args: str) -> None:
            # A failing checkout or linter must propagate its exit status to the hook.
            subprocess.run(args, cwd=root, env=env, check=True)

        # Match the object format before exposing the original object database.
        run(GIT, INIT, QUIET, FORMAT_OPTION + git(REV_PARSE, OBJECT_FORMAT))
        alternates: Path = root / ALTERNATES
        with alternates.open(CREATE_TEXT, encoding=UTF8) as output:
            # Fail if the temporary workspace already contains this file.
            output.write(objects + LF)
        # Preserve both possible main refs for migration-history checks.
        copy_baseline(REMOTE_MAIN, run)
        copy_baseline(LOCAL_MAIN, run)
        run(GIT, READ_TREE, RESET, UPDATE_WORKTREE, tree)
        verify_checkout(root, env, git(REV_PARSE, OBJECT_FORMAT))
        # Run a regression only against the verified snapshot in its own build directory.
        if target:
            # Keep the reviewed and failing builds independent of the live checkout.
            env.pop(TARGET_ENV, None)
            verify_case(root, env, target, case, failing)
        else:
            # Ordinary delivery retains the shared build cache.
            run(CARGO, RUN, LOCKED, CARGO_QUIET, END_OPTIONS, CHECK)


TEST_FLAG: Final = "--test"
TEST: Final = "test"
EXACT: Final = "--exact"
FAILED: Final = "FAILED"
OK: Final = "ok"
FAILURE_STATUS: Final = 101
ONE_TEST: Final = "running 1 test"
SUMMARY: Final = "test result:"
RED: Final = "test result: FAILED. 0 passed; 1 failed; 0 ignored;"
GREEN: Final = "test result: ok. 1 passed; 0 failed; 0 ignored;"
SUCCESS_STATUS: Final = 0
SINGLE: Final = 1
BAD_RESULT: Final = "Expected one exact test result"


def verify_case(
    root: Path, env: dict[str, str], target: str, case: str, failing: bool
) -> None:
    # Use Cargo's fixed test selector, with no shell or caller-defined flags.
    # boring:reason[24] subprocess needs one bounded argument vector for the selected test.
    argv: list[str] = [CARGO, TEST, LOCKED, TEST_FLAG, target, case, END_OPTIONS, EXACT]
    # A failing libtest suite is the only nonzero result that may be evidence.
    try:
        # Ask Cargo to report build faults and red tests through the exception path.
        result: subprocess.CompletedProcess[str] = subprocess.run(
            argv, cwd=root, env=env, capture_output=True, text=True, check=True
        )
    except subprocess.CalledProcessError as error:
        # Retain both streams so a compilation error can be distinguished from a red example.
        result = subprocess.CompletedProcess(
            argv, error.returncode, error.stdout, error.stderr
        )
    # Match the result attached to this exact name.
    status: str = FAILED if failing else OK
    expected: str = f"test {case} ... {status}"
    # Cargo also exits 101 on compiler errors, which lack a named libtest result.
    expected_status: int = FAILURE_STATUS if failing else SUCCESS_STATUS
    # The harness must actually execute the named test once and report the matching count.
    summary: str = RED if failing else GREEN
    # boring:reason[24] Share the single test transcript across the two exact-line counts.
    lines: list[str] = result.stdout.splitlines()
    # Reject compiler errors and empty, ignored, duplicate or mixed suites.
    if (
        result.returncode != expected_status
        or lines.count(ONE_TEST) != SINGLE
        or lines.count(expected) != SINGLE
        or result.stdout.count(SUMMARY) != SINGLE
        or not any(map(lambda line: line.startswith(summary), lines))
    ):
        # Expose both captured streams on malformed test output.
        raise ValueError(f"{BAD_RESULT}: {expected}\n{result.stderr}\n{result.stdout}")
    # Expose the exact executed test in Git and CI logs.
    print(expected)


def main() -> None:
    parser: argparse.ArgumentParser = argparse.ArgumentParser()
    parser.add_argument(MODE, choices=MODES)
    mode: str = parser.parse_args().mode
    check_snapshot(mode, sys.stdin)


def check_snapshot(mode: str, lines: Iterable[str]) -> None:
    # A push can deliver several independent snapshots or just deletions.
    if mode == PUSH:
        # Check every distinct tip before Git updates any remote refs.
        # boring:reason[24] Sort the distinct tree IDs so the first reported failure is reproducible.
        for tree in sorted(push_trees(lines)):
            # Propagate the first failure to block the entire push.
            check_tree(tree)
    # A commit must use staged bytes even if the working copy is already fixed.
    elif mode == INDEX:
        # write-tree also honors a temporary index used by a partial commit.
        check_tree(git(WRITE_TREE))
    else:
        # CI checks the committed checkout even when build steps generated files.
        check_tree(git(REV_PARSE, HEAD_TREE))


# Importing the helpers from the regression suite must not trigger a real check.
if __name__ == ENTRY:
    try:
        main()
    except subprocess.CalledProcessError as error:
        # Commands with captured output need their failure details replayed.
        if error.stderr:
            # Keep stdout available for the linter report.
            print(error.stderr, file=sys.stderr)
        sys.exit(error.returncode or EXECUTION_ERROR)

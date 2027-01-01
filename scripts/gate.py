"""Check the Git tree being delivered, including its own linter and lock file."""

import argparse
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


def check_tree(tree: str) -> None:
    # Hooks can export an alternate index. Resolve the tree before isolating Git.
    env: dict[str, str] = os.environ.copy()
    # Nested Git commands must never update the original checkout.
    for key in git(REV_PARSE, LOCAL_ENV).splitlines():
        # Remove only Git-local variables so the selected toolchain remains available.
        env.pop(key, None)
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
        run(CARGO, RUN, LOCKED, CARGO_QUIET, END_OPTIONS, CHECK)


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

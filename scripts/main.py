"""One project entry point per engineering task."""

import argparse
import subprocess
import sys
from typing import Final

import publish_version
import review
import workflows
from pathlib import Path

COMMIT_MSG: Final = "commit-msg"
MESSAGE_PATH: Final = "message_path"
OPTIONAL: Final = "?"

NATIVE: Final = "native"
TASK: Final = "task"
STORE_TRUE: Final = "store_true"
SETUP_HELP: Final = "Install tools on a fresh runner"
PRE_COMMIT: Final = "pre-commit"
PRE_PUSH: Final = "pre-push"
CHECK: Final = "check"
CI: Final = "ci"
PREPARE: Final = "--prepare"
INVALID: Final = "--prepare is only supported for ci and release"
ENTRY: Final = "__main__"
# boring:reason[24] argparse needs the fixed names of available workflows to validate user input.
TASKS: Final = [
    NATIVE,
    COMMIT_MSG,
    PRE_COMMIT,
    PRE_PUSH,
    CHECK,
    CI,
    publish_version.PIN,
    publish_version.RELEASE,
]


def main() -> None:
    parser: argparse.ArgumentParser = argparse.ArgumentParser()
    parser.add_argument(TASK, choices=TASKS)
    parser.add_argument(PREPARE, action=STORE_TRUE, help=SETUP_HELP)
    parser.add_argument(MESSAGE_PATH, nargs=OPTIONAL, type=Path)
    args: argparse.Namespace = parser.parse_args()
    # A hook must never implicitly install tools.
    if args.prepare and args.task != CI and args.task != publish_version.RELEASE:
        # Fail before dispatching a partially configured task.
        parser.error(INVALID)
    # Dispatch directly to one workflow, preserving Git's standard input.
    if args.task == COMMIT_MSG:
        # Git passes the original message path, including spaces.
        if args.message_path is None:
            # Missing hook input cannot supply a decision.
            parser.error(MESSAGE_PATH)
        review.commit(args.message_path)
    # Reject stray arguments on workflows that previously took none.
    # Reject arguments outside the message hook.
    elif args.message_path is not None:
        # Reject the unexpected path before dispatch.
        parser.error(MESSAGE_PATH)
    # Validate the Git index before the message hook.
    elif args.task == PRE_COMMIT:
        # Validate the index before invoking format and lint checks.
        workflows.pre_commit()
    # Pass the outgoing Git records through the push workflow.
    elif args.task == PRE_PUSH:
        # Git supplies outgoing refs on stdin.
        workflows.pre_push()
    # Local verification uses the working copy without an extra snapshot.
    elif args.task == CHECK:
        # Local checks must include edits outside the index.
        workflows.repository(workflows.ROOT)
    # The hosted suite adds the analyzer tests.
    elif args.task == CI:
        # The runner can opt into fresh tool installation.
        workflows.ci(args.prepare)
    # Exercise the native executable on its target operating system.
    elif args.task == NATIVE:
        # Package only after platform checks succeed.
        workflows.native()
    # Pinning deliberately stops before any build.
    elif args.task == publish_version.PIN:
        # This job exposes the selected source to the next job.
        publish_version.deliver(publish_version.PIN)
    # argparse leaves only release as a valid remaining task.
    else:
        # Publish from the checkout selected by pin.
        workflows.release(args.prepare)


# Imports only expose the command entry point.
if __name__ == ENTRY:
    try:
        main()
    except subprocess.CalledProcessError as error:
        # Preserve the failing tool's status and captured diagnostics.
        if error.stderr:
            print(error.stderr, file=sys.stderr)
        sys.exit(error.returncode)

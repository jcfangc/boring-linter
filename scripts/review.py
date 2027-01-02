"""Validate local review decisions and replay named regressions before delivery."""

import os
import re
from collections.abc import Iterable, Iterator
from pathlib import Path
from typing import Final

import gate

PASS: Final = "pass"
BLOCK: Final = "block"
EXEMPT: Final = "exempt"
PREFIX: Final = "Reviewer:"
CASE: Final = "Regression:"
INVALID: Final = "Keep the original message and end with one Reviewer: pass, block <reason> or exempt <reason>"
PENDING: Final = (
    "Outstanding Reviewer: block. Obtain pass or record exempt with a reason."
)
TARGET: Final = r"cargo test --test ([a-zA-Z_][a-zA-Z_0-9]*) ([a-zA-Z_][a-zA-Z_0-9]*(?:::[a-zA-Z_][a-zA-Z_0-9]*)*)"
BAD_CASE: Final = "A block requires Regression: cargo test --test TARGET CASE"
LOG: Final = "rev-list"
FORMAT: Final = "--format=%B"
END: Final = "--parents"
ORDER: Final = "--topo-order"
EXCLUDE: Final = "^"
SHOW: Final = "show"
SILENT: Final = "-s"
RANGE: Final = ".."
EVENT: Final = "GITHUB_EVENT_NAME"
PR: Final = "pull_request"
BASE: Final = "REVIEW_BASE"
HEAD: Final = "REVIEW_HEAD"
UTF8: Final = "utf-8"
COMMENT: Final = "#"
EMPTY: Final = ""
SUBJECT: Final = 0
TRAILERS: Final = 1
TEST_NAME: Final = 2
REASON: Final = re.compile(r"Reviewer: (block|exempt) (.+)")


def decision(message: str) -> str:
    """Validate a single final trailer, preserving the subject and arbitrary body."""
    body: str = message.rstrip()
    # Reject an empty message before indexing its final line.
    if not body:
        # An empty draft has no subject.
        raise ValueError(INVALID)
    line: str = body.splitlines()[-TRAILERS]
    # Keep instructions in the subject from becoming an approval.
    if (
        not body.partition(gate.LF)[SUBJECT].strip()
        or gate.LF not in body
        or body.count(gate.LF + PREFIX) != TRAILERS
        or body.startswith(PREFIX)
    ):
        # Reject absent or duplicated review outcomes.
        raise ValueError(INVALID)
    # Only the two exceptional decisions accept a free-form explanation.
    if line == f"{PREFIX} {PASS}":
        # A pass takes no additional reason.
        return PASS
    # Empty reasons do not carry any review evidence.
    reason: re.Match[str] | None = REASON.fullmatch(line)
    # Reject unknown actions and whitespace-only reasons.
    if reason is None or not reason.group(TEST_NAME).strip():
        # Reject malformed exceptions before returning a state.
        raise ValueError(INVALID)
    return reason.group(TRAILERS)


def is_case(line: str) -> bool:
    return line.startswith(CASE)


def regression(message: str) -> re.Match[str]:
    """Extract one exact Cargo integration test without evaluating message text."""
    # Stream exactly one declared regression from the original body.
    entries: Iterable[str] = filter(is_case, message.splitlines())
    # The filter is single use and contains at most one valid entry.
    labels: Iterator[str] = iter(entries)
    match: re.Match[str] | None = re.fullmatch(
        TARGET, next(labels, EMPTY).removeprefix(CASE).strip()
    )
    # Reject multiple cases so the hook cannot silently skip a defect.
    if match is None or next(labels, None) is not None:
        # A missing case cannot be replayed.
        raise ValueError(BAD_CASE)
    return match


def validate(message: str) -> str:
    # Select the extra evidence requirement once per message.
    action: str = decision(message)
    # Blocking commits must carry the failing example at creation time.
    if action == BLOCK:
        # Ensure the example is a single supported test selector.
        regression(message)
    return action


def content(line: str) -> bool:
    return not line.startswith(COMMENT)


def commit(path: Path) -> None:
    # Git supplies a draft that can include editor instructions after the trailer.
    # Use the same parser as committed history.
    validate(gate.LF.join(filter(content, path.read_text(encoding=UTF8).splitlines())))


def history(base: str, tip: str, *exclude: str) -> None:
    """Propagate the nearest newer release only along actual parent edges."""
    commits: str = gate.git(LOG, ORDER, END, base + RANGE + tip, *exclude)
    # boring:reason[24] Track only the outgoing graph frontier. Each parent inherits the nearest release until visited.
    releases: dict[str, str] = {}
    # Topological order visits a child before either of its parents.
    for line in commits.splitlines():
        # Git emits the commit first and then zero or more parent IDs.
        fields: list[str] = line.split()
        oid: str = fields[SUBJECT]
        message: str = gate.git(SHOW, SILENT, FORMAT, oid)
        action: str = validate(message)
        release: str = releases.pop(oid, EMPTY)
        release = resolve(action, message, oid, release)
        # An explicit pass takes precedence over an exemption on another path.
        # boring:reason[25] A merge carries its decision to each parent without clearing a previously required replay.
        for parent in fields[TRAILERS:]:
            # Keep an existing pass when the other branch was waived.
            releases[parent] = inherited(releases.get(parent, EXEMPT), release)


def resolve(action: str, message: str, oid: str, release: str) -> str:
    # The nearest newer decision must close each earlier blocked example.
    if action == BLOCK:
        # Propagate the same resolution across consecutive blocks.
        replay(message, oid, release)
        return release
    # A reasoned waiver ends replay for the preceding segment.
    return oid if action == PASS else EXEMPT


def inherited(previous: str, release: str) -> str:
    # A shared ancestor reached via a pass still requires replay.
    return release if previous == EXEMPT else previous


def replay(message: str, oid: str, release: str) -> None:
    # No descendant has accepted this block yet.
    if not release:
        # Stop before invoking any test from unresolved history.
        raise ValueError(PENDING)
    # Preserve the explicit escape hatch without invoking Cargo.
    if release == EXEMPT:
        # Release the segment without running any test.
        return
    case: re.Match[str] = regression(message)
    # Reproduce the failure before accepting the reviewed snapshot.
    gate.check_tree(oid, case.group(TRAILERS), case.group(TEST_NAME), True)
    gate.check_tree(release, case.group(TRAILERS), case.group(TEST_NAME), False)


REMOTE_OID: Final = 3


def record(line: str) -> None:
    fields: list[str] = line.split()
    # Ref deletions must supply a complete record as well.
    if len(fields) != gate.PUSH_FIELDS:
        # Reject incomplete records before indexing the ref fields.
        raise ValueError(gate.BAD_PUSH)
    outgoing(fields[gate.LOCAL_OID], fields[REMOTE_OID])


def outgoing(local: str, remote: str) -> None:
    # Git reports all-zero IDs for a deleted ref and for a previously absent base.
    if local.strip(gate.ZERO):
        # A feature ref may have incorporated already released history since its last push.
        if remote.strip(gate.ZERO):
            # Exclude released commits from the outgoing feature range.
            history(remote, local, EXCLUDE + gate.REMOTE_MAIN)
        else:
            # A new feature branch starts at the tracked main history.
            history(gate.REMOTE_MAIN, local)


def pull_request() -> None:
    # GitHub's synthetic merge and pre-policy history carry no developer decision.
    if os.environ.get(EVENT) == PR:
        # Use the actual contributor tip for the PR.
        history(os.environ[BASE], os.environ[HEAD])

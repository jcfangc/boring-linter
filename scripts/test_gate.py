"""Exercise index and outgoing snapshots without publishing anything."""

import io
import os
import subprocess
import sys
import tempfile
import unittest
from contextlib import ExitStack
from pathlib import Path
from typing import Final
from unittest.mock import patch

import gate
import review

UPDATE: Final = "update-ref"
APPROVED: Final = "Reviewed change\n\nReviewer: pass"

CREATE_TEXT: Final = "x"
START: Final = 0
CODE_WIDTH: Final = 1
ROOT_ATTRIBUTE: Final = "ROOT"
PATH: Final = "PATH"
CARGO: Final = "cargo"
LOCK: Final = "boring.lock"
UTF8: Final = "utf-8"
EXECUTABLE: Final = 0o755
CLEAN: Final = 0
WARNING: Final = 1
ERROR: Final = 2
INIT: Final = "init"
QUIET: Final = "-q"
BRANCH: Final = "-b"
MAIN: Final = "main"
ADD: Final = "add"
WRITE_TREE: Final = "write-tree"
REV_PARSE: Final = "rev-parse"
REPLACE: Final = "replace"
HEAD: Final = "HEAD"
CONFIG: Final = "-c"
USER: Final = "user.name=fixture"
EMAIL: Final = "user.email=test@example.org"
COMMIT: Final = "commit"
MESSAGE: Final = "-qm"
FIRST: Final = "first"
DELETION: Final = "deleted 0000 old 0"
INVALID: Final = "source missing-fields"
ARGV: Final = "argv"
STDIN: Final = "stdin"
SCRIPT: Final = "scripts/gate.py"
ONE_CHECK: Final = 1
TWO_CHECKS: Final = 2
THREE_CHECKS: Final = 3
EMPTY: Final = ""
FAILURE_CODES: Final = range(WARNING, ERROR + 1)
ALTERNATE: Final = "alternate.index"
TRACE: Final = "checked-trees"
FAKE_CARGO: Final = (
    '#!/bin/sh\n[ "$*" = "run --locked --quiet -- check" ] || exit 2\n'
    "test -f boring.lock || exit 2\n"
    'pwd >> "$TEST_GATE_TRACE"\n'
    'exit "$(cat boring.lock)"\n'
)


# Use real Git objects and replace only the expensive Cargo invocation.
ATTRIBUTES: Final = ".gitattributes"
IDENTITY: Final = "boring.lock ident\n"
MARKER: Final = "$Id$"
INVALID_BYTES: Final = "checkout conversion"
# boring:reason[24] Three delivery modes share the checkout invariant.
MODES_TO_VERIFY: Final = [gate.INDEX, gate.PUSH, gate.CI]


FILTER_POLICY: Final = "boring.lock filter=fixture\n"
SMUDGE: Final = "filter.fixture.smudge"
SUBSTITUTE: Final = "tr 1 0"
COUNT_ONE: Final = "1"


# Exercise each delivery mode against real Git objects and a tracing runner.
class GateTest(unittest.TestCase):
    def test_injected_checkout_filter_is_never_invoked(self) -> None:
        # A harmless smudge would turn a failing snapshot into a passing checkout.
        with (self.root / ATTRIBUTES).open(CREATE_TEXT, encoding=UTF8) as attributes:
            # Select the filter for the tracked lock only.
            attributes.write(FILTER_POLICY)
        gate.git(ADD, ATTRIBUTES)
        tree: str = self.stage(WARNING)
        with (
            patch.dict(
                os.environ,
                GIT_CONFIG_COUNT=COUNT_ONE,
                GIT_CONFIG_KEY_0=SMUDGE,
                GIT_CONFIG_VALUE_0=SUBSTITUTE,
            ),
            self.assertRaises(subprocess.CalledProcessError) as failure,
        ):
            # The runner must observe the original warning, including injected configuration.
            gate.check_tree(tree)
        self.assertEqual(failure.exception.returncode, WARNING)
        self.assert_removed(ONE_CHECK)

    def test_checkout_expansion_must_stop_before_cargo(self) -> None:
        # Git expands ident without any external filter or user configuration.
        with (self.root / ATTRIBUTES).open(CREATE_TEXT, encoding=UTF8) as attributes:
            # An otherwise valid snapshot includes this checkout policy.
            attributes.write(IDENTITY)
        self.lock.write(MARKER)
        self.lock.flush()
        gate.git(ADD, LOCK, ATTRIBUTES)
        tip: str = self.commit()
        # All delivery modes must reject checkout drift before the fake runner starts.
        for mode in MODES_TO_VERIFY:
            # Failure from the fake runner would mean it already saw transformed bytes.
            with self.assertRaisesRegex(RuntimeError, INVALID_BYTES):
                # Push reads one normal outgoing tip while CI and index ignore stdin.
                gate.check_snapshot(mode, io.StringIO(f"source {tip} main 0\n"))
        self.assertFalse(self.trace.exists())

    def setUp(self) -> None:
        # Every case owns the object store, fake tool and checkout trace.
        temporary: tempfile.TemporaryDirectory[str] = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        self.trace = self.root / TRACE
        patches: ExitStack = ExitStack()
        self.addCleanup(patches.close)
        patches.enter_context(patch.object(gate, ROOT_ATTRIBUTE, self.root))
        gate.git(INIT, QUIET, BRANCH, MAIN)
        # Hold the original handle throughout the test, even after the lock is staged.
        self.lock = patches.enter_context(
            (self.root / LOCK).open(CREATE_TEXT, encoding=UTF8)
        )
        cargo: Path = self.root / CARGO
        with cargo.open(CREATE_TEXT, encoding=UTF8) as output:
            # Fail if the temporary workspace already contains this file.
            output.write(FAKE_CARGO)
        cargo.chmod(EXECUTABLE)
        patches.enter_context(
            patch.dict(
                os.environ,
                PATH=str(self.root) + os.pathsep + os.environ[PATH],
                TEST_GATE_TRACE=str(self.trace),
            )
        )

    def set_code(self, code: int) -> None:
        # The fixture stores exactly one ASCII digit, so rewrites never need truncation.
        value: str = str(code)
        self.assertEqual(len(value), CODE_WIDTH)
        self.lock.seek(START)
        self.lock.write(value)
        self.lock.flush()

    def stage(self, code: int) -> str:
        # The tracked lock supplies the exit code for this exact tree.
        self.set_code(code)
        gate.git(ADD, LOCK)
        return gate.git(WRITE_TREE)

    def commit(self) -> str:
        # Keep identities local to the test command.
        gate.git(CONFIG, USER, CONFIG, EMAIL, COMMIT, MESSAGE, FIRST)
        return gate.git(REV_PARSE, HEAD)

    def assert_removed(self, count: int) -> None:
        # Check cleanup after both successful and rejected deliveries.
        paths: list[str] = self.trace.read_text(encoding=UTF8).splitlines()
        self.assertEqual(len(paths), count)
        # Every recorded checkout must have been deleted by its context manager.
        self.assertFalse(any(Path(path).exists() for path in paths))

    def test_index_is_independent_of_unstaged_repairs(self) -> None:
        # A warning and an execution error must both propagate unchanged.
        for code in FAILURE_CODES:
            # A clean working copy cannot repair the staged snapshot.
            tree: str = self.stage(code)
            self.set_code(CLEAN)
            with self.assertRaises(subprocess.CalledProcessError) as failure:
                # Force the check to use the original object ID.
                gate.check_tree(tree)
            self.assertEqual(failure.exception.returncode, code)
        gate.check_tree(self.stage(CLEAN))
        self.assert_removed(THREE_CHECKS)

    # A local feature update may cross a hosted merge.
    def test_remote_main_history_is_not_revalidated_on_feature_update(self) -> None:
        # Begin with legacy history already accepted by the remote.
        self.stage(WARNING)
        old: str = self.commit()
        self.stage(CLEAN)
        main: str = self.commit()
        gate.git(UPDATE, gate.REMOTE_MAIN, main)
        self.stage(WARNING)
        gate.git(CONFIG, USER, CONFIG, EMAIL, COMMIT, MESSAGE, APPROVED)
        # The old remote feature branch predates a merge already accepted on main.
        review.outgoing(gate.git(REV_PARSE, HEAD), old)
        self.stage(CLEAN)
        # An unmarked commit unique to this branch must still block delivery.
        with self.assertRaises(ValueError):
            # The new local message has no decision.
            review.outgoing(self.commit(), old)

    def test_push_checks_distinct_tips_and_ignores_deletions(self) -> None:
        # A dirty commit and a clean replacement must remain distinct.
        before: str = self.stage(WARNING)
        commit: str = self.commit()
        after: str = self.stage(CLEAN)
        lines: str = f"source {commit} target 0\nother {after} branch 0\n{DELETION}\n"
        trees: set[str] = gate.push_trees(io.StringIO(lines))
        self.assertEqual(len(trees), TWO_CHECKS)
        self.assertIn(before, trees)
        self.assertIn(after, trees)
        with self.assertRaises(subprocess.CalledProcessError):
            # Check the older tip while the working copy is clean.
            gate.check_tree(before)
        gate.check_tree(after)
        self.assert_removed(TWO_CHECKS)

    def test_push_deduplicates_equal_trees_and_cleans_up(self) -> None:
        # A commit and its tree object should trigger a single invocation.
        tree: str = self.stage(CLEAN)
        commit: str = self.commit()
        lines: str = f"source {commit} target 0\nother {tree} branch 0\n{DELETION}\n"
        self.invoke(gate.PUSH, lines)
        self.assert_removed(ONE_CHECK)

    def test_ci_ignores_a_clean_index_after_a_failing_commit(self) -> None:
        # A CI build step can change both the index and working copy.
        self.stage(WARNING)
        self.commit()
        self.stage(CLEAN)
        with self.assertRaises(subprocess.CalledProcessError) as failure:
            # CI must read HEAD even after the repair was staged.
            self.invoke(gate.CI)
        self.assertEqual(failure.exception.returncode, WARNING)
        self.assert_removed(ONE_CHECK)

    def test_local_replacement_cannot_change_push_or_ci_tree(self) -> None:
        # The pushed commit and CI HEAD both contain the warning.
        self.stage(CLEAN)
        clean: str = self.commit()
        self.stage(WARNING)
        outgoing: str = self.commit()
        gate.git(REPLACE, outgoing, clean)
        with self.assertRaises(subprocess.CalledProcessError) as push:
            # A local replacement ref is absent from the remote object graph.
            self.invoke(gate.PUSH, f"source {outgoing} target 0\n")
        self.assertEqual(push.exception.returncode, WARNING)
        with self.assertRaises(subprocess.CalledProcessError) as ci:
            # CI must resolve HEAD to the same original tree as pre-push.
            self.invoke(gate.CI)
        self.assertEqual(ci.exception.returncode, WARNING)
        self.assert_removed(TWO_CHECKS)

    def test_malformed_push_fails_before_checking_any_tree(self) -> None:
        # Reject a truncated input stream rather than checking just the valid prefix.
        tree: str = self.stage(CLEAN)
        with self.assertRaises(ValueError):
            # The first valid ref must not be checked until all refs resolve.
            self.invoke(gate.PUSH, f"source {tree} target 0\n{INVALID}\n")
        self.assertFalse(self.trace.exists())

    def test_only_deletions_need_no_checkout(self) -> None:
        # No local snapshot is delivered when the only update removes a ref.
        self.invoke(gate.PUSH, DELETION)
        self.assertFalse(self.trace.exists())

    def test_alternate_index_is_checked_without_touching_default_index(self) -> None:
        # Keep the failing content exclusively in the temporary commit index.
        clean: str = self.stage(CLEAN)
        alternate: Path = self.root / ALTERNATE
        with patch.dict(os.environ, GIT_INDEX_FILE=str(alternate)):
            # A later edit to the working copy cannot repair the alternate tree.
            staged: str = self.stage(WARNING)
            self.set_code(CLEAN)
            with self.assertRaises(subprocess.CalledProcessError) as failure:
                # Resolve write-tree through the hook dispatch, then isolate nested Git.
                self.invoke(gate.INDEX)
            self.assertEqual(failure.exception.returncode, WARNING)
            self.assertEqual(gate.git(WRITE_TREE), staged)
        self.assertEqual(gate.git(WRITE_TREE), clean)
        self.assert_removed(ONE_CHECK)

    def invoke(self, mode: str, lines: str = EMPTY) -> None:
        # Reproduce the hook command and its input stream without touching a remote.
        # boring:reason[24] argparse reads a concrete argv containing the script and the selected hook mode.
        argv: list[str] = [SCRIPT, mode]
        with (
            patch.object(sys, ARGV, argv),
            patch.object(sys, STDIN, io.StringIO(lines)),
        ):
            # Run the production argument parser and dispatch.
            gate.main()

"""Exercise review trailers and outgoing history independently of compilation."""

import subprocess
import unittest
from pathlib import Path
from unittest.mock import patch

import gate

import review

PASS: str = "Subject\n\nOriginal body\n\nReviewer: pass"
BLOCK: str = "Regression\n\nRegression: cargo test --test sample fails\nReviewer: block write failed"
ESCAPE: str = "Emergency fix\n\nReviewer: exempt reviewer offline"


ZERO_RESULT: str = "running 0 tests\n\ntest result: ok. 0 passed; 0 failed;\n\ntest missing ... FAILED\n"
COMPILER: str = "compilation failed"
FAKE: str = "sample"
ABSENT: str = "missing"
RUNNER: str = "run"


# boring:reason[24] Each fixed fixture describes one invalid message or one short commit sequence.
INVALID: str = """subject|Reviewer: pass|subject

Reviewer: exempt |subject

Reviewer: block"""
SEP: str = "|"
EXTRA: str = " extra"
MORE: str = "\nmore"
DUP: str = "\nReviewer: pass"
MISSING: str = "missing"
GIT: str = "git"
CHECK: str = "check_tree"
BASE: str = "base"
TIP: str = "tip"
BAD_NAME: str = "fails; echo command"
IGNORE: str = "Ignored:"
TARGET: str = "fails"
CHILD: str = "0"
PARENT: str = "1"
STEP: int = 1
RED: str = "running 1 test\ntest fails ... FAILED\ntest result: FAILED. 0 passed; 1 failed; 0 ignored;"
GREEN: str = (
    "running 1 test\ntest fails ... ok\ntest result: ok. 1 passed; 0 failed; 0 ignored;"
)


# Exercise local decisions and replay over bounded commit graphs.
class ReviewTest(unittest.TestCase):
    def test_local_commit_accepts_block_but_requires_one_final_decision(self) -> None:
        # All three decisions are legal locally.
        self.assertEqual(review.validate(BLOCK), review.BLOCK)
        self.assertEqual(review.validate(PASS), review.PASS)
        self.assertEqual(review.validate(ESCAPE), review.EXEMPT)
        # Keep one named rejection per input for failure reporting.
        for message in INVALID.split(SEP):
            # Invalid evidence cannot count as an independent decision.
            with self.assertRaises(ValueError, msg=message):
                # Parse each invalid message exactly as the hook would.
                review.decision(message)
        self.reject(PASS + gate.LF + BLOCK)
        self.reject(PASS + MORE)
        self.reject(PASS + EXTRA)
        self.reject(PASS + DUP)

    def reject(self, message: str) -> None:
        # Both malformed decisions and unusable examples must fail locally.
        with self.assertRaises(ValueError):
            # Check both the decision and its required evidence.
            review.validate(message)

    def test_only_the_latest_decision_can_release_a_block(self) -> None:
        # The history stream is newest first, as emitted by git rev-list.
        self.blocked(BLOCK)
        self.blocked(BLOCK, ESCAPE, BLOCK)
        self.blocked(PASS, MISSING)
        self.verify(ESCAPE, BLOCK)
        self.verify(PASS, BLOCK)
        self.verify(PASS, ESCAPE, BLOCK)

    def blocked(self, *history: str) -> None:
        # Refuse a pending defect even after an earlier waiver.
        with self.assertRaises(ValueError):
            # Only a descendant can close an earlier decision.
            self.verify(*history)

    def verify(self, *history: str) -> None:
        # Build one linear chain using decimal commit identifiers.
        graph: str = gate.LF.join(f"{i} {i + STEP}" for i in range(len(history)))
        # boring:reason[24] The mocked Git stream stores the fixed graph followed by one message per node.
        with (
            # boring:reason[26] unittest.mock consumes this ordered Git response sequence.
            # boring:reason[24] The fixture supplies at most four bounded mock responses.
            patch.object(gate, GIT, side_effect=(graph, *history)),
            patch.object(gate, CHECK) as check,
        ):
            # Only the pass directly following a block requires replay.
            review.history(BASE, TIP)
            # boring:reason[26] Match the complete two-commit regression example in this bounded test matrix.
            # boring:reason[24] Match exactly one red and one green revision in the replay case.
            if history == (PASS, BLOCK):
                # Verify red and green snapshots independently.
                check.assert_any_call(PARENT, FAKE, TARGET, True)
                check.assert_any_call(CHILD, FAKE, TARGET, False)
            else:
                # Waived examples must not require a working Cargo installation.
                check.assert_not_called()

    def test_compiler_failure_and_zero_cases_are_not_a_red_test(self) -> None:
        # Preserve Cargo’s compiler status with a misleading stdout line.
        failure: subprocess.CalledProcessError = subprocess.CalledProcessError(
            gate.FAILURE_STATUS, FAKE, ZERO_RESULT, COMPILER
        )
        # A fabricated result line after an empty suite used to satisfy the gate.
        with (
            patch.object(subprocess, RUNNER, side_effect=failure),
            self.assertRaises(ValueError),
        ):
            # A zero-test transcript is never accepted.
            # boring:reason[24] The simulated Cargo invocation uses an empty environment.
            gate.verify_case(Path.cwd(), {}, FAKE, ABSENT, True)

    def test_accepts_the_named_failure_and_only_the_named_success(self) -> None:
        # Accept only the matching harness outcome.
        self.result(RED, gate.FAILURE_STATUS, True)
        self.result(GREEN, gate.SUCCESS_STATUS, False)
        # A green candidate cannot claim a red example.
        with self.assertRaises(ValueError):
            # Reject a green run in the red slot.
            self.result(GREEN, gate.SUCCESS_STATUS, True)
        # Two independent test summaries do not represent one selected case.
        with self.assertRaises(ValueError):
            # Reject duplicate test summaries.
            self.result(RED + gate.LF + RED, gate.FAILURE_STATUS, True)

    def result(self, text: str, code: int, failing: bool) -> None:
        # Model one named libtest transcript and return status.
        result: subprocess.CompletedProcess[str] = subprocess.CompletedProcess(
            FAKE, code, text, review.EMPTY
        )
        # Keep the test name, status and runner interface independent of the parser.
        failure: subprocess.CalledProcessError | None = (
            subprocess.CalledProcessError(code, FAKE, text, review.EMPTY)
            # Only failed Cargo runs raise a status exception.
            if code
            else None
        )
        # Mirror check=True for both the success and exception routes.
        with patch.object(subprocess, RUNNER, return_value=result, side_effect=failure):
            # Exercise the same result parser as snapshot delivery.
            # boring:reason[24] The patched runner requires no project environment entries.
            gate.verify_case(Path.cwd(), {}, FAKE, TARGET, failing)

    def test_no_shell_or_missing_case(self) -> None:
        # Reject additional shell text and missing selectors.
        self.reject(BLOCK.replace(TARGET, BAD_NAME))
        self.reject(BLOCK.replace(review.CASE, IGNORE))

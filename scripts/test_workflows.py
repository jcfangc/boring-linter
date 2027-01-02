"""Exercise composition without publishing, installing or calling a real toolchain."""

import ast
import io
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from typing import Final
from unittest.mock import patch

import checks
import gate
import installation
import main
import review
import publish_version
import workflows

LAST: Final = -1
DOT: Final = "."
ONE_SPLIT: Final = 1
SNAPSHOT: Final = "check_snapshot"
REPOSITORY: Final = "repository"
PREFLIGHT: Final = "preflight"
ANALYZER: Final = "test_analyzer"
STDIN: Final = "stdin"
ARGV: Final = "argv"
PROGRAM: Final = "scripts/main.py"
OUTGOING: Final = "outgoing"
SOURCE_ID: Final = "local"
REMOTE_ID: Final = "remote"
RECORD: Final = "refs/heads/main local refs/heads/main remote\n"
FAIL: Final = 1
RUN: Final = "run"
TOKEN: Final = "test-token"
ENV: Final = "os.environ"
WORKFLOWS: Final = "workflows"
DELIVERY: Final = "publish_version"
ENTRY: Final = "main"
LEGACY: Final = "check"
TAG: Final = "v0.1.0"
OTHER: Final = "v0.2.0"
ROOT: Final = "ROOT"
VERSION: Final = "version"
DELIVER: Final = "deliver"
URL: Final = "https://example.invalid/installer"
PAYLOAD: Final = b"expected"
WRONG: Final = b"wrong"
CHECKS_PATH: Final = "scripts/checks.py"
INSTALLATION_PATH: Final = "scripts/installation.py"
UTF8: Final = "utf-8"


# The same compositions must work for CLI dispatch and direct calls from a developer.
class WorkflowTests(unittest.TestCase):
    def test_push_preserves_stdin_and_composes_repository_suite(self) -> None:
        # boring:reason[24] argparse consumes this fixed invocation as argv.
        argv: list[str] = [PROGRAM, main.PRE_PUSH]
        records: io.StringIO = io.StringIO(RECORD)
        with (
            patch.object(sys, ARGV, argv),
            patch.object(sys, STDIN, records),
            patch.object(review, OUTGOING) as outgoing,
            patch.object(gate, SNAPSHOT) as snapshot,
            patch.object(workflows, REPOSITORY) as suite,
        ):
            # Validate decisions before replaying the same input for snapshot checks.
            main.main()
        outgoing.assert_called_once_with(SOURCE_ID, REMOTE_ID)
        # boring:reason[24] Compare the single outgoing record handed to the tree checker.
        snapshot.assert_called_once_with(gate.PUSH, [RECORD])
        suite.assert_called_once_with(workflows.ROOT)

    def test_failed_index_blocks_further_work(self) -> None:
        # Simulate a rejected index while the working tree is clean.
        with (
            patch.object(
                gate, SNAPSHOT, side_effect=subprocess.CalledProcessError(FAIL, PROGRAM)
            ) as snapshot,
            patch.object(workflows, PREFLIGHT) as preflight,
            self.assertRaises(subprocess.CalledProcessError),
        ):
            # An unsuccessful snapshot cannot be masked by a clean working copy.
            workflows.pre_commit()
        snapshot.assert_called_once_with(gate.INDEX, sys.stdin)
        preflight.assert_not_called()

    def test_ci_reuses_repository_suite_and_removes_tokens(self) -> None:
        # Use sentinel credentials to detect leakage into verification tools.
        with (
            patch.dict(ENV, GH_TOKEN=TOKEN, GITHUB_TOKEN=TOKEN),
            patch.object(gate, SNAPSHOT) as snapshot,
            patch.object(workflows, REPOSITORY) as suite,
            patch.object(checks, ANALYZER) as analyzer,
        ):
            # No setup or real toolchain is needed to test the workflow boundary.
            workflows.ci(False)
        snapshot.assert_called_once_with(gate.CI, sys.stdin)
        suite.assert_called_once_with(workflows.ROOT)
        analyzer.assert_called_once_with(workflows.ROOT, workflows.clean_environment())
        self.assertNotIn(publish_version.GH_TOKEN, analyzer.call_args.args[LAST])
        self.assertNotIn(publish_version.GITHUB_TOKEN, analyzer.call_args.args[LAST])

    def test_mismatched_source_stops_before_publication(self) -> None:
        # Capture the caller directory before switching to pinned sources.
        current: Path = Path.cwd()
        with tempfile.TemporaryDirectory() as directory:
            # Use a separate directory to exercise restoration on failure.
            root: Path = Path(directory)
            (root / workflows.PINNED).mkdir()
            with (
                patch.object(workflows, ROOT, root),
                patch.dict(ENV, BORING_LINTER_VERSION=TAG),
                patch.object(publish_version, VERSION, return_value=OTHER),
                patch.object(publish_version, DELIVER) as deliver,
                self.assertRaises(RuntimeError),
            ):
                # A mismatched tag must fail before setup or publication.
                workflows.release(False)
            deliver.assert_not_called()
        self.assertEqual(Path.cwd(), current)

    def test_installer_must_match_checkout(self) -> None:
        # Supply mismatched bytes without contacting the network.
        with (
            patch.object(installation.subprocess, RUN) as run,
            self.assertRaises(RuntimeError),
        ):
            # A successful download with different bytes must never reach Bash.
            run.return_value.stdout = WRONG
            installation.fetch_installer(URL, TOKEN, PAYLOAD)
        run.assert_called_once()

    def test_capabilities_never_import_workflows(self) -> None:
        # Both independent capability modules share this dependency constraint.
        self.check_imports(CHECKS_PATH)
        self.check_imports(INSTALLATION_PATH)

    def check_imports(self, filename: str) -> None:
        # Inspect syntax without executing any module code.
        tree: ast.Module = ast.parse(
            (workflows.ROOT / filename).read_text(encoding=UTF8)
        )
        # The AST walk includes imports inside functions and conditionals.
        for node in ast.walk(tree):
            # Nested imports must obey the same direction.
            self.assert_no_reverse_imports(node)

    def assert_no_reverse_imports(self, node: ast.AST) -> None:
        # Only import statements create module dependencies in this check.
        if not isinstance(node, ast.Import | ast.ImportFrom):
            # Ignore syntax unrelated to imports.
            return
        # Named submodules are explicit on direct from-imports.
        if (
            isinstance(node, ast.ImportFrom)
            and node.module is not None
            and node.module != checks.SCRIPTS_DIR
        ):
            # The module itself determines the dependency.
            self.assertFalse(self.reverse(node.module))
            return
        # Package and relative imports expose the target as a member.
        for item in node.names:
            # Inspect original names before local aliasing.
            self.assertFalse(self.reverse(item.name))

    @staticmethod
    def reverse(module: str) -> bool:
        # Compare the final component for fully qualified imports.
        leaf: str = module.rsplit(DOT, ONE_SPLIT)[LAST]
        return leaf == WORKFLOWS or leaf == DELIVERY or leaf == ENTRY or leaf == LEGACY

"""Compatibility CLI for existing check.py callers."""

import argparse
from pathlib import Path
from typing import Final

import workflows

ROOT: Final = workflows.ROOT
INSTALLED: Final = "--installed-linter"
INSTALLED_HELP: Final = (
    "Run the native Python regression tests against an installed binary."
)
SOURCE: Final = "--source"
SOURCE_HELP: Final = "Repository checkout to test."
PRE_COMMIT: Final = "--pre-commit"
HOOK_HELP: Final = "Run the local Ruff and Clippy checks after the index gate."
STORE_TRUE: Final = "store_true"
ENTRY: Final = "__main__"


def main() -> None:
    parser: argparse.ArgumentParser = argparse.ArgumentParser()
    modes: argparse._MutuallyExclusiveGroup = parser.add_mutually_exclusive_group()
    modes.add_argument(INSTALLED, type=Path, help=INSTALLED_HELP)
    modes.add_argument(PRE_COMMIT, action=STORE_TRUE, help=HOOK_HELP)
    parser.add_argument(SOURCE, type=Path, default=ROOT, help=SOURCE_HELP)
    args: argparse.Namespace = parser.parse_args()
    root: Path = args.source.resolve(strict=True)
    # Keep old flags as adapters to the same workflow functions.
    if args.pre_commit:
        # The historical caller already checked its index.
        workflows.preflight(root)
    # An explicit binary selects only installed-artifact tests.
    elif args.installed_linter is not None:
        # Verify the supplied artifact independently of the working copy.
        workflows.verify_installed(root, args.installed_linter)
    else:
        # Run the full source suite for the selected checkout.
        workflows.repository(root)


# Importing this adapter must not invoke the toolchain.
if __name__ == ENTRY:
    main()

"""Verify the configured Clippy and Ruff policy with positive and negative controls."""

import argparse
import itertools
import json
import os
import shutil
import subprocess
import sys
import tempfile
import tomllib
from collections.abc import Iterable, Iterator, Set
from dataclasses import dataclass
from pathlib import Path
from typing import Final

CREATE_TEXT: Final = "x"
CREATE_BINARY: Final = "xb"
READ_BINARY: Final = "rb"
RUST: Final = """pub fn excessive(a: bool, mut b: bool, c: bool) {
    if a {
        while b {
            if c { return; } b = false;
        }
    }
}

pub fn shallow(a: bool, b: bool) {
    if a {
        if b { std::hint::black_box(()); }
    }
}

pub fn eager(items: impl Iterator<Item = u32>) -> usize {
    items.collect::<Vec<_>>().len()
}

pub fn streaming(items: impl Iterator<Item = u32>) -> usize {
    items.count()
}

use std::any::Any as Erased;
pub type Hidden = Box<dyn Erased>;
pub fn bounded<T: Erased>(value: T) -> T { value }
pub fn qualified(_: &dyn core::any::Any) {}

mod local {
    pub trait Any {}
}
pub fn unrelated(_: &dyn local::Any) {}
pub fn misleading_text() -> &'static str { "std::any::Any" }
"""

PYTHON: Final = """def excessive(a, b, c):
    if a:
        while b:
            if c:
                return True
    return False


def shallow(a, b):
    if a:
        if b:
            return True
    return False


def eager(items):
    return any([item for item in items])


def streaming(items):
    return any(item for item in items)


import typing as t
from typing import Any as Erased


def imported(
    value: Erased,
) -> t.Any:
    return value


def forward(value: "t.Any") -> int:
    return 1


class Any:
    pass


def unrelated(value: Any) -> str:
    return "typing.Any"
"""


# Probe locations refer to the two embedded sources above, including blank lines.
@dataclass(frozen=True, order=True)
class Location:
    code: str
    line: int


CLIPPY: Final = "Clippy"
RUFF: Final = "Ruff"
DISALLOWED: Final = "clippy::disallowed_types"
NESTING: Final = "clippy::excessive_nesting"
COLLECT: Final = "clippy::needless_collect"
ANN: Final = "ANN401"
# boring:reason[24] Exact span sets collapse duplicate Cargo messages across test and library targets.
RUST_ANY: Final = {
    Location(DISALLOWED, 23),
    Location(DISALLOWED, 24),
    Location(DISALLOWED, 25),
    Location(DISALLOWED, 26),
}
# boring:reason[24] The full policy checks the same Any cases plus nesting and eager collection.
RUST_ALL: Final = RUST_ANY | {Location(NESTING, 4), Location(COLLECT, 16)}
# boring:reason[24] Ruff must report each parameter, return and forward annotation independently.
PYTHON_ANY: Final = {Location(ANN, 29), Location(ANN, 30), Location(ANN, 34)}
# boring:reason[24] Only the full control suite includes these two non-annotation rules.
PYTHON_ALL: Final = PYTHON_ANY | {Location("PLR1702", 2), Location("C419", 17)}

MANIFEST: Final = "Cargo.toml"
BINARY_READ: Final = "rb"
UTF8: Final = "utf-8"
LINTS: Final = "lints"
# boring:reason[24] Reuse one empty fallback table for missing optional Cargo lint sections.
EMPTY_TABLE: Final[dict] = {}
WORKSPACE: Final = "workspace"
PACKAGE: Final = "package"
CLIPPY_KEY: Final = "clippy"
LEVEL: Final = "level"
WARN: Final = "warn"
DENY: Final = "deny"
FORBID: Final = "forbid"
EMPTY: Final = ""
PROBE_PACKAGE: Final = '[package]\nname = "native-policy-probe"\nversion = "0.0.0"\nedition = "2024"\n[lints.clippy]\n'
HIDDEN_CONFIG: Final = ".clippy.toml"
CONFIG: Final = "clippy.toml"
SRC: Final = "src"
LIB: Final = "src/lib.rs"
TARGET: Final = "target"
TARGET_ENV: Final = "CARGO_TARGET_DIR"
CARGO: Final = "cargo"
# boring:reason[24] Cargo consumes a fixed argv for offline probe initialization.
GENERATE: Final = [CARGO, "generate-lockfile", "--offline"]
# boring:reason[24] Keep the complete Clippy invocation fixed across the two probe modes.
CLIPPY_COMMAND: Final = [
    CARGO,
    CLIPPY_KEY,
    "--locked",
    "--all-targets",
    "--message-format=json",
]
REASON: Final = "reason"
COMPILER: Final = "compiler-message"
MESSAGE: Final = "message"
CODE: Final = "code"
SPANS: Final = "spans"
PRIMARY: Final = "is_primary"
FILENAME: Final = "file_name"
LINE: Final = "line_start"
LOCATION: Final = "location"
ROW: Final = "row"
# boring:reason[24] Keep Ruff's stdin filename and no-fix options together in one reusable argument list.
RUFF_ARGS: Final = [
    "check",
    "--no-fix",
    "--no-fix-only",
    "--output-format",
    "json",
    "--exit-zero",
    "--stdin-filename",
    "boring_native_policy_probe.py",
    "-",
]
RUFF_FLAG: Final = "--ruff"
RUFF_BIN: Final = "ruff"
ROOT_FLAG: Final = "--root"
ANY_FLAG: Final = "--any-only"
RUST_MODE: Final = "rust"
PYTHON_MODE: Final = "python"
# boring:reason[24] argparse uses both choices for validation and help output.
LANGUAGES: Final = [RUST_MODE, PYTHON_MODE]
PROBE_PREFIX: Final = "boring-native-policy-"
PASSED: Final = "Native lint policy probes passed."
ENTRY: Final = "__main__"


POLICY_MISMATCH: Final = 3


class PolicyMismatch(SystemExit):
    """The tool ran and its control diagnostics did not match."""


def check_locations(
    tool: str, actual: Iterable[Location], expected: Set[Location]
) -> None:
    """Compare only selected rules, retaining unexpected spans for negative controls."""
    # boring:reason[24] Collapse repeated spans before comparing both directions of the diagnostic contract.
    observed: set[Location] = set(actual)
    # Unexpected positives are just as important as missing diagnostics.
    if observed != expected:
        # boring:reason[24] Sort only the bounded missing controls for reproducible failure output.
        missing: list[Location] = sorted(expected - observed)
        # boring:reason[24] Sort unexpected probe locations to make failures independent of compiler ordering.
        unexpected: list[Location] = sorted(observed - expected)
        raise PolicyMismatch(
            f"{tool} policy probe failed. Missing diagnostics: {missing}. "
            f"Unexpected diagnostics: {unexpected}. "
            "Check the project's native lint configuration."
        )


def enabled(value: object) -> bool:
    """Cargo accepts a plain level or a table with level and priority."""
    # Priority changes ordering but does not enable an otherwise allowed lint.
    if isinstance(value, dict):
        # Read only the configured level from the detailed form.
        value = value.get(LEVEL)
    return value == WARN or value == DENY or value == FORBID


def clippy_settings(root: Path) -> str:
    # Copy policy into a dependency-free package so the probe stays offline.
    try:
        # Only an absent project manifest qualifies for the repository-level review.
        with (root / MANIFEST).open(BINARY_READ) as manifest:
            # Parse the project settings before deciding whether the workspace owns them.
            config: dict = tomllib.load(manifest)
    except FileNotFoundError as error:
        # Standalone Rust snippets have no Cargo policy. Other I/O and parse errors must stop the check.
        raise PolicyMismatch(
            f"Missing {MANIFEST} for the Clippy policy probe."
        ) from error
    lints: dict = config.get(LINTS, EMPTY_TABLE)
    # Virtual workspaces and inheriting members use workspace lint definitions.
    if lints.get(WORKSPACE) or PACKAGE not in config:
        # Missing workspace policy should surface as missing probe diagnostics.
        lints = config.get(WORKSPACE, EMPTY_TABLE).get(LINTS, EMPTY_TABLE)
    clippy: dict = lints.get(CLIPPY_KEY, EMPTY_TABLE)
    # Probe with warning severity so all diagnostics can be compared together.
    return EMPTY.join(
        map(
            lambda name: f'{name} = "warn"\n',
            filter(lambda name: enabled(clippy.get(name)), LINT_NAMES),
        )
    )


# boring:reason[24] Each Clippy rule has one manifest key even when it produces multiple spans.
LINT_NAMES: Final = ["excessive_nesting", "needless_collect", "disallowed_types"]


def clippy_locations(line: str) -> Iterator[Location]:
    """Ignore build events and secondary labels from the Cargo JSON stream."""
    event: dict = json.loads(line)
    # Cargo emits status and artifact records alongside compiler output.
    if event.get(REASON) != COMPILER:
        # These events have no source diagnostics.
        return
    message: dict = event[MESSAGE]
    code: dict | None = message.get(CODE)
    # Compiler notes can have no lint code at all.
    if not code or not code.get(CODE):
        # Uncoded notes cannot satisfy a configured lint.
        return
    # A diagnostic can identify several independent primary spans.
    for span in message[SPANS]:
        # boring:reason[25] Only primary labels belonging to the probe source count toward its expected locations.
        if span[PRIMARY] and span[FILENAME] == LIB:
            # Retain line numbers to distinguish real violations from lookalikes.
            yield Location(code[CODE], span[LINE])


def selected(
    locations: Iterable[Location], expected: Set[Location]
) -> Iterator[Location]:
    """Only ignore rules outside the requested probe, never unexpected lines."""
    # boring:reason[24] Reuse the selected rule codes across the whole diagnostic stream.
    codes: set[str] = set(map(lambda site: site.code, expected))
    return filter(lambda site: site.code in codes, locations)


def verify_clippy(root: Path, probe: Path, any_only: bool = False) -> None:
    # Reproduce the project's Clippy configuration without compiling its dependencies.
    with (probe / MANIFEST).open(CREATE_TEXT, encoding=UTF8) as destination:
        # Fail if the temporary workspace already contains this file.
        destination.write(PROBE_PACKAGE + clippy_settings(root))
    config: Path = root / HIDDEN_CONFIG
    # Clippy prefers the hidden configuration when both files exist.
    if not config.is_file():
        # Fall back to the conventional filename.
        config = root / CONFIG
    # Leave the probe unconfigured when the project supplies no file.
    if config.is_file():
        # Preserve the selected filename so Clippy discovers it normally.
        with (
            config.open(READ_BINARY) as settings,
            (probe / config.name).open(CREATE_BINARY) as copy,
        ):
            # The probe owns only the destination created by this call.
            shutil.copyfileobj(settings, copy)
    (probe / SRC).mkdir()
    with (probe / LIB).open(CREATE_TEXT, encoding=UTF8) as destination:
        # Fail if the temporary workspace already contains this file.
        destination.write(RUST)
    subprocess.run(GENERATE, cwd=probe, check=True)
    env: dict[str, str] = os.environ.copy()
    env[TARGET_ENV] = str(probe / TARGET)
    output: str = subprocess.run(
        CLIPPY_COMMAND,
        cwd=probe,
        env=env,
        check=True,
        stdout=subprocess.PIPE,
        text=True,
    ).stdout
    # Rust type checks must remain independent of the optional nesting controls.
    expected: Set[Location] = RUST_ANY if any_only else RUST_ALL
    locations: Iterator[Location] = itertools.chain.from_iterable(
        map(clippy_locations, output.splitlines())
    )
    check_locations(CLIPPY, selected(locations, expected), expected)


def ruff_location(message: dict) -> Location:
    """Normalize Ruff's nested location without changing its one-based line."""
    return Location(message[CODE], message[LOCATION][ROW])


def verify_ruff(root: Path, ruff: str, any_only: bool = False) -> None:
    # boring:reason[24] subprocess needs the caller-selected Ruff executable and options in one argument vector.
    command: list[str] = [ruff, *RUFF_ARGS]
    output: str = subprocess.run(
        command, cwd=root, check=True, input=PYTHON, stdout=subprocess.PIPE, text=True
    ).stdout
    # The standalone annotation check should not depend on collection policy.
    expected: Set[Location] = PYTHON_ANY if any_only else PYTHON_ALL
    locations: Iterator[Location] = map(ruff_location, json.loads(output))
    check_locations(RUFF, selected(locations, expected), expected)


def main() -> None:
    parser: argparse.ArgumentParser = argparse.ArgumentParser()
    parser.add_argument(RUFF_FLAG, default=RUFF_BIN)
    parser.add_argument(ROOT_FLAG, type=Path, default=Path.cwd())
    parser.add_argument(ANY_FLAG, choices=LANGUAGES)
    args: argparse.Namespace = parser.parse_args()
    with tempfile.TemporaryDirectory(prefix=PROBE_PREFIX) as directory:
        # Clean probe build products on success and failure.
        probe: Path = Path(directory)
        # Python-only projects should not require a Rust installation.
        if args.any_only != PYTHON_MODE:
            # Select the narrow type policy only for the embedded Rust check.
            verify_clippy(args.root, probe, args.any_only == RUST_MODE)
        # Skip Ruff when invoked solely to probe Clippy disallowed types.
        if args.any_only != RUST_MODE:
            # Use the caller-selected executable, including isolated CI installations.
            verify_ruff(args.root, args.ruff, args.any_only == PYTHON_MODE)
    print(PASSED)


# The regression suite imports the diagnostic comparator directly.
if __name__ == ENTRY:
    try:
        main()
    except PolicyMismatch as mismatch:
        print(mismatch, file=sys.stderr)
        raise SystemExit(POLICY_MISMATCH) from mismatch

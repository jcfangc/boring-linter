"""Exercise the native policy probe's exact diagnostic contract."""

import json
import tomllib
import unittest
from pathlib import Path
from itertools import repeat
from typing import Final

from check_native_policy import Location, check_locations, clippy_locations, selected

ROOT: Final = Path(__file__).resolve().parent.parent
BORING_CONFIG: Final = ROOT / "boring-linter.json"
RUFF_CONFIG: Final = ROOT / "ruff.toml"
SKIPPED: Final = "skip_directories"
EXCLUDED: Final = "exclude"
TARGET: Final = "target"
UTF8: Final = "utf-8"
SINGLE_HIT: Final = 1
RUFF: Final = "Ruff"
CLIPPY: Final = "Clippy"
MISSING: Final = "Missing diagnostics"
UNEXPECTED: Final = "Unexpected diagnostics"
NESTING: Final = Location("PLR1702", 2)
COLLECTION: Final = Location("C419", 17)
EAGER: Final = Location("clippy::needless_collect", 16)
STREAMING: Final = Location("clippy::needless_collect", 20)
# boring:reason[24] Reuse the same expected controls for exact and incomplete Ruff reports.
RUFF_EXPECTED: Final = {NESTING, COLLECTION}
# boring:reason[24] Test selection against a single expected positive and multiple negative controls.
CLIPPY_EXPECTED: Final = {EAGER}
# boring:reason[24] Keep the unrelated rule and wrong line in the same input stream to distinguish their handling.
MIXED: Final = [NESTING, EAGER, STREAMING]
EVENT: Final = """{
    "reason": "compiler-message",
    "message": {
        "code": {"code":"clippy::needless_collect"},
        "spans": [
            {"is_primary":true, "file_name":"src/lib.rs","line_start":16},
            {"is_primary":false,"file_name":"src/lib.rs","line_start":20},
            {"is_primary":true, "file_name":"other.rs","line_start":20}
        ]
    }
}"""


# Test the comparator without requiring either native tool on PATH.
class NativePolicyTest(unittest.TestCase):
    def test_ruff_and_boring_share_fixture_boundary(self) -> None:
        # Keep independent project inputs out of the hook without hiding test drivers.
        skipped: list[str] = json.loads(BORING_CONFIG.read_text(encoding=UTF8))[SKIPPED]
        excluded: list[str] = tomllib.loads(RUFF_CONFIG.read_text(encoding=UTF8))[
            EXCLUDED
        ]
        skipped.append(TARGET)
        self.assertCountEqual(excluded, skipped)

    def test_expected_diagnostics_are_accepted(self) -> None:
        # A complete set satisfies the policy regardless of iteration order.
        check_locations(RUFF, RUFF_EXPECTED, RUFF_EXPECTED)

    def test_missing_rule_is_rejected(self) -> None:
        # An absent collection warning means the configuration is incomplete.
        with self.assertRaisesRegex(SystemExit, MISSING):
            # Nesting alone cannot demonstrate collection policy.
            check_locations(RUFF, repeat(NESTING, SINGLE_HIT), RUFF_EXPECTED)

    def test_warning_at_wrong_location_is_rejected(self) -> None:
        # A warning at a negative control is unexpected even if the code matches.
        with self.assertRaisesRegex(SystemExit, UNEXPECTED):
            # A warning on the streaming example must fail the negative control.
            check_locations(CLIPPY, repeat(STREAMING, SINGLE_HIT), CLIPPY_EXPECTED)

    def test_selection_keeps_unexpected_lines_of_requested_rules(self) -> None:
        # The selected rule must retain every one of its reported locations.
        with self.assertRaisesRegex(SystemExit, UNEXPECTED):
            # Filtering by exact location here would discard the false positive.
            check_locations(CLIPPY, selected(MIXED, CLIPPY_EXPECTED), CLIPPY_EXPECTED)

    def test_only_primary_probe_spans_count(self) -> None:
        # Secondary labels and spans from other files must not count as probe hits.
        check_locations(CLIPPY, clippy_locations(EVENT), CLIPPY_EXPECTED)

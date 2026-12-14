"""Exercise the native policy probe's exact diagnostic contract."""

import unittest

from check_native_policy import check_locations


class NativePolicyTest(unittest.TestCase):
    def test_expected_diagnostics_are_accepted(self) -> None:
        diagnostics = {("PLR1702", 2), ("C419", 17)}
        check_locations("Ruff", diagnostics, diagnostics)

    def test_missing_rule_is_rejected(self) -> None:
        with self.assertRaisesRegex(SystemExit, "Missing diagnostics"):
            check_locations("Ruff", {("PLR1702", 2)}, {("PLR1702", 2), ("C419", 17)})

    def test_warning_at_wrong_location_is_rejected(self) -> None:
        with self.assertRaisesRegex(SystemExit, "Unexpected diagnostics"):
            check_locations(
                "Clippy",
                {("clippy::needless_collect", 20)},
                {("clippy::needless_collect", 16)},
            )

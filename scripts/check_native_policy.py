"""Verify the configured Clippy and Ruff policy with positive and negative controls."""

import argparse
import json
import os
import shutil
import subprocess
import sys
import tempfile
import tomllib
from pathlib import Path

RUST = """pub fn excessive(a: bool, mut b: bool, c: bool) {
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

PYTHON = """def excessive(a, b, c):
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

CLIPPY = ["cargo", "clippy", "--locked", "--all-targets"]


def check_locations(
    tool: str, actual: set[tuple[str, int]], expected: set[tuple[str, int]]
) -> None:
    if actual != expected:
        missing = sorted(expected - actual)
        unexpected = sorted(actual - expected)
        raise SystemExit(
            f"{tool} policy probe failed. Missing diagnostics: {missing}. "
            f"Unexpected diagnostics: {unexpected}. "
            "Check the project's native lint configuration."
        )


def verify_clippy(root: Path, probe: Path, any_only: bool = False) -> None:
    # Mirror the native policy without compiling the project's dependencies.
    with (root / "Cargo.toml").open("rb") as manifest:
        config = tomllib.load(manifest)
    lints = config.get("lints", {})
    if lints.get("workspace") or "package" not in config:
        lints = config.get("workspace", {}).get("lints", {})
    clippy = lints.get("clippy", {})
    # The probe compares diagnostic locations independently of their severity.
    levels = []
    for name in ("excessive_nesting", "needless_collect", "disallowed_types"):
        level = clippy.get(name)
        if isinstance(level, dict):
            level = level.get("level")
        if level in ("warn", "deny", "forbid"):
            levels.append(f'{name} = "warn"\n')
    (probe / "Cargo.toml").write_text(
        '[package]\nname = "native-policy-probe"\nversion = "0.0.0"\nedition = "2024"\n'
        "[lints.clippy]\n" + "".join(levels),
        encoding="utf-8",
    )
    for name in (".clippy.toml", "clippy.toml"):
        if (root / name).is_file():
            shutil.copyfile(root / name, probe / name)
            break
    source = probe / "src"
    source.mkdir()
    (source / "lib.rs").write_text(RUST, encoding="utf-8")
    subprocess.run(["cargo", "generate-lockfile", "--offline"], cwd=probe, check=True)
    output = subprocess.run(
        [*CLIPPY, "--message-format=json"],
        cwd=probe,
        env=os.environ | {"CARGO_TARGET_DIR": str(probe / "target")},
        check=True,
        stdout=subprocess.PIPE,
        text=True,
    ).stdout
    target_codes = {
        "clippy::excessive_nesting",
        "clippy::needless_collect",
        "clippy::disallowed_types",
    }
    actual: set[tuple[str, int]] = set()
    for line in output.splitlines():
        event = json.loads(line)
        if event.get("reason") == "compiler-message":
            message = event["message"]
            code = (message.get("code") or {}).get("code")
            if code in target_codes:
                for span in message["spans"]:
                    if span["is_primary"] and span["file_name"] == "src/lib.rs":
                        actual.add((code, span["line_start"]))
    expected = {
        ("clippy::disallowed_types", 23),
        ("clippy::disallowed_types", 24),
        ("clippy::disallowed_types", 25),
        ("clippy::disallowed_types", 26),
    }
    if any_only:
        actual = {item for item in actual if item[0] == "clippy::disallowed_types"}
    else:
        expected |= {("clippy::excessive_nesting", 4), ("clippy::needless_collect", 16)}
    check_locations("Clippy", actual, expected)


def verify_ruff(root: Path, ruff: str, any_only: bool = False) -> None:
    output = subprocess.run(
        [
            ruff,
            "check",
            "--no-fix",
            "--no-fix-only",
            "--output-format",
            "json",
            "--exit-zero",
            "--stdin-filename",
            "boring_native_policy_probe.py",
            "-",
        ],
        cwd=root,
        check=True,
        input=PYTHON,
        stdout=subprocess.PIPE,
        text=True,
    ).stdout
    actual = {
        (message["code"], message["location"]["row"]) for message in json.loads(output)
    }
    expected = {("ANN401", 29), ("ANN401", 30), ("ANN401", 34)}
    if not any_only:
        expected |= {("PLR1702", 2), ("C419", 17)}
    codes = {code for code, _ in expected}
    check_locations("Ruff", {item for item in actual if item[0] in codes}, expected)


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--ruff", default="ruff")
    parser.add_argument("--root", type=Path, default=Path.cwd())
    parser.add_argument("--any-only", choices=("rust", "python"))
    args = parser.parse_args()
    with tempfile.TemporaryDirectory(prefix="boring-native-policy-") as directory:
        probe = Path(directory)
        if args.any_only != "python":
            verify_clippy(args.root, probe, args.any_only == "rust")
        if args.any_only != "rust":
            verify_ruff(args.root, args.ruff, args.any_only == "python")
    print("Native lint policy probes passed.")


if __name__ == "__main__":
    main()

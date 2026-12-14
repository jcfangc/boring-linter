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

ROOT = Path(__file__).resolve().parents[1]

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
            "Check the project's rule activation and nesting limits."
        )


def verify_clippy(root: Path, probe: Path) -> None:
    # Mirror the native policy without compiling the project's dependencies.
    with (root / "Cargo.toml").open("rb") as manifest:
        clippy = tomllib.load(manifest).get("lints", {}).get("clippy", {})
    levels = "".join(
        f"{name} = {json.dumps(clippy[name])}\n"
        for name in ("excessive_nesting", "needless_collect")
        if name in clippy
    )
    (probe / "Cargo.toml").write_text(
        '[package]\nname = "native-policy-probe"\nversion = "0.0.0"\nedition = "2024"\n'
        f"[lints.clippy]\n{levels}",
        encoding="utf-8",
    )
    shutil.copyfile(root / "clippy.toml", probe / "clippy.toml")
    source = probe / "src"
    source.mkdir()
    (source / "lib.rs").write_text(RUST, encoding="utf-8")
    subprocess.run(["cargo", "generate-lockfile", "--offline"], cwd=probe, check=True)
    output = subprocess.run(
        [*CLIPPY, "--message-format=json"],
        cwd=probe,
        env=os.environ | {"CARGO_TARGET_DIR": str(root / "target")},
        check=True,
        stdout=subprocess.PIPE,
        text=True,
    ).stdout
    target_codes = {"clippy::excessive_nesting", "clippy::needless_collect"}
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
    check_locations(
        "Clippy",
        actual,
        {("clippy::excessive_nesting", 4), ("clippy::needless_collect", 16)},
    )


def verify_ruff(root: Path, probe: Path, ruff: str) -> None:
    fixture = probe / "native_policy_probe.py"
    fixture.write_text(PYTHON, encoding="utf-8")
    output = subprocess.run(
        [
            ruff,
            "check",
            "--config",
            str(root / "ruff.toml"),
            "--output-format",
            "json",
            "--exit-zero",
            str(fixture),
        ],
        cwd=root,
        check=True,
        stdout=subprocess.PIPE,
        text=True,
    ).stdout
    actual = {
        (message["code"], message["location"]["row"]) for message in json.loads(output)
    }
    check_locations("Ruff", actual, {("PLR1702", 2), ("C419", 17)})


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--ruff", default="ruff")
    args = parser.parse_args()
    with tempfile.TemporaryDirectory(prefix="boring-native-policy-") as directory:
        probe = Path(directory)
        verify_clippy(ROOT, probe)
        verify_ruff(ROOT, probe, args.ruff)
    print("Native lint policy probes passed.")


if __name__ == "__main__":
    main()

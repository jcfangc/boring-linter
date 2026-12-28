//! Resolve the CLI under test once per invocation so release verification can substitute its binary.
use std::process::Command;

mod consts;
mod test_support_for_cli;
pub use consts::*;
pub use test_support_for_cli::Fixture;
pub use test_support_for_cli::replacement;

pub fn command() -> Command {
    let executable =
        std::env::var_os(RUNNER_ENV).unwrap_or_else(|| env!("CARGO_BIN_EXE_boring-linter").into());
    Command::new(executable)
}

/// One CLI scope selector paired with its repository-relative operand.
pub struct Scope {
    pub flag: &'static str,
    pub path: &'static str,
}

/// A persisted decision includes an explanation for this specific scope.
pub struct Exemption {
    pub flag: &'static str,
    pub path: &'static str,
    pub reason: &'static str,
}

/// An ordered rule occurrence. Multiple findings can share a source line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Site {
    pub rule: u64,
    pub line: u64,
}

pub const fn site(rule: u64, line: u64) -> Site {
    Site { rule, line }
}

/// A source location for comparing diagnostics across files.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Location<'a> {
    pub path: &'a str,
    pub line: u64,
}

pub const fn location(path: &str, line: u64) -> Location<'_> {
    Location { path, line }
}

/// Compare every reported line in order, preserving repeated occurrences.
pub fn assert_lines(rows: &[serde_json::Value], expected: &[u64]) {
    let actual = rows.iter().map(|row| row[LINE_KEY].as_u64().unwrap());
    assert!(
        actual.eq(expected.iter().copied()),
        "expected {expected:?}, received {rows:?}"
    );
}

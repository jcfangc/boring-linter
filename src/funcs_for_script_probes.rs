//! theme: script_probes
//! Use paired scripts to distinguish active Ruff rules from a broken tool or configuration.

use std::collections::BTreeSet;
use std::io::{self, Write};
use std::path::Path;
use std::process::{Command, Stdio};

use boring_linter::{Diagnostic, Severity};

use crate::funcs_for_ruff::{RuffFinding, decode};

use boring_linter::consts::{RUFF_PROBES, RuffProbe};

const SAMPLE: &str = r#"from typing import Any

def arguments(value, *args, **kwargs) -> None:  # ANN001 ANN002 ANN003
    pass

def public(value: int):  # ANN201
    return value

def _private(value: int):  # ANN202
    return value

def dynamic(value: Any) -> None:  # ANN401
    pass

class Probe:
    def __str__(self):  # ANN204
        return "probe"

    @staticmethod
    def static_method():  # ANN205
        pass

    @classmethod
    def class_method(cls):  # ANN206
        pass

def leaked() -> None:
    handle = open("probe.txt")  # SIM115
    handle.close()
"#;

const CONTROL: &str = r#"
def typed(value: int, *args: int, **kwargs: int) -> None:
    pass

def _typed(value: int) -> int:
    return value

class Checked:
    def __str__(self) -> str:
        return "checked"

    @staticmethod
    def static_method() -> None:
        pass

    @classmethod
    def class_method(cls) -> None:
        pass

def managed() -> None:
    with open("probe.txt") as handle:
        handle.read()
"#;

const RUFF_ENV: &str = "BORING_LINTER_CHECK_RUFF";
const RUFF: &str = "ruff";
const STDIN: &str = "-";
const PROBE_OPTIONS: &[&str] = &[
    "check",
    "--no-fix",
    "--no-fix-only",
    "--no-cache",
    "--force-exclude",
    "--output-format",
    "json",
    "--stdin-filename",
];
const SUCCESS: i32 = 0;
const FINDINGS: i32 = 1;
const MARKER: char = '#';
const FIRST_LINE: usize = 1;

pub(crate) fn probe_script_policy<'a>(
    root: &Path,
    path: &'a Path,
    numbers: &[u16],
) -> io::Result<Vec<Diagnostic<'a>>> {
    // An unrelated rule selection needs no executable or project configuration.
    if !RUFF_PROBES
        .iter()
        .any(|probe| numbers.contains(&probe.number))
    {
        // Keep unrelated scans independent of tool availability.
        return Ok(Default::default());
    }
    let executable = std::env::var_os(RUFF_ENV).unwrap_or_else(|| RUFF.into());
    let mut child = Command::new(executable)
        .current_dir(root)
        .args(PROBE_OPTIONS)
        .arg(root.join(path))
        .arg(STDIN)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| io::Error::other(format!("could not start Ruff for {path:?}: {error}")))?;
    let submitted = child
        .stdin
        .take()
        .unwrap()
        .write_all(format!("{SAMPLE}{CONTROL}").as_bytes());
    let output = child.wait_with_output()?;
    // Prefer the configuration error from Ruff when the process closed its input early.
    if !matches!(output.status.code(), Some(SUCCESS | FINDINGS)) {
        // Include the target path because per-file settings may differ across scripts.
        return Err(io::Error::other(format!(
            "Ruff failed for {path:?}: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        )));
    }
    submitted?;
    let actual = decode(&output.stdout, output.status.success())
        .map_err(|e| io::Error::other(format!("Ruff probe for {path:?}: {e}")))?;
    Ok(compare(path, numbers, &actual))
    // boring:reason[51] Close stdin after submission and reap the same process before interpreting its exit status.
}

fn compare<'a>(path: &'a Path, numbers: &[u16], actual: &[RuffFinding]) -> Vec<Diagnostic<'a>> {
    // boring:reason[24] Return one independently actionable diagnostic per mismatched probe in the finite catalog.
    RUFF_PROBES
        .iter()
        .filter(|probe| numbers.contains(&probe.number))
        .filter_map(|&RuffProbe { number, code }| {
            // boring:reason[24] Record the marked sample rows to distinguish expected omissions from reports on the control.
            let expected: BTreeSet<_> = SAMPLE
                .lines()
                .enumerate()
                // boring:reason[26] enumerate supplies each sample line together with its zero-based index.
                .filter_map(|(line, text)| {
                    // Only markers after the comment delimiter declare an expected violation.
                    let marker = text.split_once(MARKER)?.1;
                    marker
                        .split_whitespace()
                        .any(|word| word == code)
                        .then_some(line + FIRST_LINE)
                })
                .collect();
            // boring:reason[24] Compare distinct rows because Ruff may emit several messages for the same declaration.
            let matched: BTreeSet<_> = actual
                .iter()
                .filter(|finding| finding.code == code)
                .map(|finding| {
                    // Only the marker row matters when Ruff reports several columns.
                    let location = &finding.location;
                    location.row.get()
                })
                .collect();
            (matched != expected).then(|| {
                // Retain the public rule identity for file-specific confirmations.
                let rule = crate::rules::by_number(number).unwrap();
                Diagnostic {
                    rule: rule.code,
                    path,
                    line: FIRST_LINE,
                    severity: Severity::Review,
                    cause: format!(
                        "Ruff {code} probe expected lines {expected:?} and reported {matched:?}."
                    ),
                    remedy: rule.requirements,
                    exemption_reason: None,
                }
            })
        })
        .collect()
}

#[cfg(test)]
mod tests_for_compare;

#[cfg(test)]
mod tests_for_probe_script_policy;

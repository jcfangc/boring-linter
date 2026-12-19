use std::collections::BTreeSet;
use std::io::{self, Write};
use std::path::Path;
use std::process::{Command, Stdio};

use boring_linter::{Diagnostic, Severity};

use crate::funcs_for_ruff::RuffFinding;

pub(crate) const RUFF_PROBES: &[(u16, &str)] = &[
    (34, "ANN001"),
    (35, "ANN002"),
    (36, "ANN003"),
    (37, "ANN201"),
    (38, "ANN202"),
    (39, "ANN204"),
    (40, "ANN205"),
    (41, "ANN206"),
    (42, "ANN401"),
    (43, "SIM115"),
];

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

pub(crate) fn probe_script_policy<'a>(
    root: &Path,
    path: &'a Path,
    numbers: &[u16],
) -> io::Result<Vec<Diagnostic<'a>>> {
    let executable = std::env::var_os("BORING_LINTER_CHECK_RUFF").unwrap_or_else(|| "ruff".into());
    let mut command = Command::new(executable);
    let mut child = command
        .current_dir(root)
        .args([
            "check",
            "--no-fix",
            "--no-fix-only",
            "--no-cache",
            "--force-exclude",
            "--output-format",
            "json",
            "--stdin-filename",
        ])
        .arg(root.join(path))
        .arg("-")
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
    if !matches!(output.status.code(), Some(0 | 1)) {
        return Err(io::Error::other(format!(
            "Ruff failed for {path:?}: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        )));
    }
    submitted?;
    let actual: Vec<RuffFinding> = serde_json::from_slice(&output.stdout)?;
    Ok(RUFF_PROBES
        .iter()
        .filter(|(number, _)| numbers.contains(number))
        .filter_map(|&(number, code)| {
            let expected: BTreeSet<_> = SAMPLE
                .lines()
                .enumerate()
                .filter_map(|(line, text)| {
                    let (_, marker) = text.split_once('#')?;
                    marker
                        .split_whitespace()
                        .any(|word| word == code)
                        .then_some(line + 1)
                })
                .collect();
            let matched: BTreeSet<_> = actual
                .iter()
                .filter(|finding| finding.code == code)
                .map(|finding| finding.location.row.get())
                .collect();
            (matched != expected).then(|| {
                let rule = crate::rules::by_number(number).unwrap();
                Diagnostic {
                    rule: rule.code,
                    path,
                    line: 1,
                    severity: Severity::Review,
                    cause: format!(
                        "Ruff {code} probe expected lines {expected:?} and reported {matched:?}."
                    ),
                    remedy: rule.requirements,
                    exemption_reason: None,
                }
            })
        })
        .collect())
}

use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

use boring_linter::{Diagnostic, Severity};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PyrightReport {
    general_diagnostics: Vec<PyrightFinding>,
    summary: PyrightSummary,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PyrightSummary {
    files_analyzed: usize,
    error_count: usize,
}

#[derive(Deserialize)]
struct PyrightFinding {
    file: PathBuf,
    severity: String,
    message: String,
    range: PyrightRange,
}

#[derive(Deserialize)]
struct PyrightRange {
    start: PyrightPosition,
}

#[derive(Deserialize)]
struct PyrightPosition {
    line: u32,
}

pub(crate) fn check_types(executable: &Path, files: &[PathBuf]) -> io::Result<PyrightReport> {
    let output = Command::new(executable)
        .args(["--outputjson", "--level", "error"])
        .args(files)
        .output()
        .map_err(|error| io::Error::other(format!("could not run Pyright: {error}")))?;
    if !matches!(output.status.code(), Some(0 | 1)) || !output.stderr.is_empty() {
        return Err(io::Error::other(format!(
            "Pyright failed ({}): {}",
            output.status,
            String::from_utf8_lossy(&output.stderr).trim_end()
        )));
    }
    let mut report: PyrightReport = serde_json::from_slice(&output.stdout)
        .map_err(|error| io::Error::other(format!("could not read Pyright JSON: {error}")))?;
    report
        .general_diagnostics
        .retain(|item| item.severity == "error");
    let error_count = report.general_diagnostics.len();
    if report.summary.files_analyzed == 0 {
        return Err(io::Error::other("Pyright analyzed no files."));
    }
    if error_count != report.summary.error_count || output.status.success() != (error_count == 0) {
        return Err(io::Error::other(
            "Pyright exit status and JSON findings disagree.",
        ));
    }
    report.general_diagnostics.sort_by(|a, b| {
        (&a.file, a.range.start.line, &a.message).cmp(&(&b.file, b.range.start.line, &b.message))
    });
    Ok(report)
}

impl PyrightReport {
    pub(crate) fn diagnostics(&self, current: &Path) -> Vec<Diagnostic<'_>> {
        self.general_diagnostics
            .iter()
            .map(|item| Diagnostic {
                rule: "PYTHON_SCRIPT_TYPE",
                path: item.file.strip_prefix(current).unwrap_or(&item.file),
                line: item.range.start.line as usize + 1,
                severity: Severity::Error,
                cause: item.message.clone(),
                remedy: "Correct the type error reported by Pyright.",
                exemption_reason: None,
            })
            .collect()
    }
}

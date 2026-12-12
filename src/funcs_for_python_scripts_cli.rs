use std::io;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::process::Command;

use boring_linter::{Diagnostic, Severity};
use clap::Args;
use serde::Deserialize;

use crate::funcs_for_pyright::check_types;
use crate::{Format, render, validate_file};

#[derive(Args)]
pub(crate) struct PythonScriptArgs {
    /// Python files explicitly selected as engineering automation scripts.
    #[arg(required = true)]
    files: Vec<PathBuf>,
    /// Ruff executable from the project's tool environment.
    #[arg(long, default_value = "ruff")]
    ruff: PathBuf,
    /// Also type-check the scripts using this Pyright executable and project configuration.
    #[arg(long)]
    pyright: Option<PathBuf>,
    #[arg(long, value_enum, default_value = "human")]
    format: Format,
}

#[derive(Deserialize)]
struct RuffFinding {
    filename: PathBuf,
    location: RuffLocation,
    code: String,
    message: String,
}

#[derive(Deserialize)]
struct RuffLocation {
    row: NonZeroUsize,
}

pub(crate) fn run_python_scripts(args: PythonScriptArgs) -> io::Result<bool> {
    for path in &args.files {
        validate_file(path)?;
        if path.extension().is_none_or(|extension| extension != "py") {
            return Err(io::Error::other(format!(
                "Expected a Python source file: {path:?}"
            )));
        }
    }
    let mut results = run_ruff(
        &args.ruff,
        &args.files,
        &[
            "check",
            "--isolated",
            "--ignore-noqa",
            "--select",
            "ANN001,ANN002,ANN003,ANN201,ANN202,ANN204,ANN205,ANN206",
        ],
    )?;
    results.extend(run_ruff(&args.ruff, &args.files, &["format", "--check"])?);
    results.sort_by(|a, b| {
        (&a.filename, a.location.row, &a.code, &a.message).cmp(&(
            &b.filename,
            b.location.row,
            &b.code,
            &b.message,
        ))
    });
    let current = std::env::current_dir()?;
    let type_report = if let Some(pyright) = &args.pyright {
        let absolute_files: Vec<_> = args
            .files
            .iter()
            .map(std::path::absolute)
            .collect::<io::Result<_>>()?;
        Some(check_types(pyright, &absolute_files)?)
    } else {
        None
    };
    let mut findings: Vec<_> = results
        .iter()
        .map(|result| Diagnostic {
            rule: if result.code == "unformatted" {
                "PYTHON_SCRIPT_FORMAT"
            } else {
                "PYTHON_SCRIPT_ANNOTATIONS"
            },
            path: result
                .filename
                .strip_prefix(&current)
                .unwrap_or(&result.filename),
            line: result.location.row.get(),
            severity: Severity::Error,
            cause: format!("Ruff {}: {}", result.code, result.message),
            remedy: if result.code == "unformatted" {
                "Run ruff format on the file."
            } else {
                "Use explicit parameter and return annotations in engineering scripts."
            },
            exemption_reason: None,
        })
        .collect();
    if let Some(report) = &type_report {
        findings.extend(report.diagnostics(&current));
    }
    render(io::stdout().lock(), args.format, &findings)?;
    Ok(!findings.is_empty())
}

fn run_ruff(executable: &Path, files: &[PathBuf], mode: &[&str]) -> io::Result<Vec<RuffFinding>> {
    let output = Command::new(executable)
        .args(mode)
        .args([
            "--no-cache",
            "--no-force-exclude",
            "--output-format",
            "json",
            "--",
        ])
        .args(files)
        .output()
        .map_err(|error| io::Error::other(format!("could not run Ruff: {error}")))?;
    if !matches!(output.status.code(), Some(0 | 1)) {
        return Err(io::Error::other(format!(
            "Ruff failed ({}): {}",
            output.status,
            String::from_utf8_lossy(&output.stderr).trim_end()
        )));
    }
    let results: Vec<RuffFinding> = serde_json::from_slice(&output.stdout)?;
    if output.status.success() != results.is_empty() {
        return Err(io::Error::other(
            "Ruff exit status and JSON findings disagree.",
        ));
    }
    if let Some(error) = results
        .iter()
        .find(|result| result.code == "invalid-syntax")
    {
        return Err(io::Error::other(format!(
            "{}:{}: {}",
            error.filename.display(),
            error.location.row,
            error.message
        )));
    }
    Ok(results)
}

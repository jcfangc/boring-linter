use std::io;
use std::path::PathBuf;
use std::process::Command;

use boring_linter::{Diagnostic, Severity};
use clap::Args;
use serde::Deserialize;

use crate::{Format, render};

#[derive(Args)]
pub(crate) struct PythonCollectionArgs {
    /// Directory containing the project's pytest configuration.
    #[arg(long, default_value = ".")]
    project: PathBuf,
    /// Interpreter from the project's test environment.
    #[arg(long, default_value = "python3")]
    python: PathBuf,
    /// Paths or node IDs to collect, relative to the project.
    targets: Vec<String>,
    /// Require each collected test in this selection to be a Hypothesis test.
    #[arg(long)]
    require_hypothesis: bool,
    #[arg(long, value_enum, default_value = "human")]
    format: Format,
}

pub(crate) fn run_python_collection(args: PythonCollectionArgs) -> io::Result<bool> {
    let project = std::path::absolute(&args.project)?;
    if args.project.to_str().is_none() || !project.is_dir() {
        return Err(io::Error::other(format!(
            "expected a UTF-8 project directory: {:?}",
            args.project
        )));
    }
    let interpreter = if args.python.components().count() > 1 || args.python.is_absolute() {
        std::path::absolute(&args.python)?
    } else {
        args.python
    };
    let mut command = Command::new(interpreter);
    command.current_dir(project);
    if args.require_hypothesis {
        command.args(["-c", include_str!("python/pytest_hypothesis_probe.py")]);
    } else {
        command.args(["-m", "pytest", "--collect-only", "-q", "--"]);
    }
    let output = command.args(&args.targets).output()?;
    match output.status.code() {
        Some(0) if args.require_hypothesis => {
            render_hypothesis_findings(&output.stdout, args.format)
        }
        Some(0) => {
            render(io::stdout().lock(), args.format, &[])?;
            Ok(false)
        }
        Some(5) => {
            let finding = Diagnostic {
                rule: "PYTEST_COLLECTION",
                path: &args.project,
                line: 1,
                severity: Severity::Error,
                cause: "Pytest collected no tests for the selected project or targets.".into(),
                remedy: "Check pytest discovery settings and select the intended test paths.",
                exemption_reason: None,
            };
            render(io::stdout().lock(), args.format, &[finding])?;
            Ok(true)
        }
        _ => {
            let details = if output.stderr.is_empty() {
                &output.stdout
            } else {
                &output.stderr
            };
            Err(io::Error::other(format!(
                "pytest collection failed ({}): {}",
                output.status,
                String::from_utf8_lossy(details).trim_end()
            )))
        }
    }
}

#[derive(Deserialize)]
struct CollectedTest {
    path: PathBuf,
    line: std::num::NonZeroUsize,
    node_id: String,
}

fn render_hypothesis_findings(source: &[u8], format: Format) -> io::Result<bool> {
    let mut missing: Vec<CollectedTest> = serde_json::from_slice(source).map_err(|error| {
        io::Error::other(format!(
            "could not read Hypothesis collection results: {error}"
        ))
    })?;
    missing.sort_by(|a, b| (&a.path, a.line, &a.node_id).cmp(&(&b.path, b.line, &b.node_id)));
    let cwd = std::env::current_dir()?;
    let findings: Vec<_> = missing.iter().map(|item| Diagnostic {
        rule: "PYTHON_HYPOTHESIS",
        path: item.path.strip_prefix(&cwd).unwrap_or(&item.path),
        line: item.line.get(),
        severity: Severity::Error,
        cause: format!("Collected property test {:?} is not a Hypothesis test.", item.node_id),
        remedy: "Use Hypothesis for this property test, or select only the property-test targets.",
        exemption_reason: None,
    }).collect();
    render(io::stdout().lock(), format, &findings)?;
    Ok(!findings.is_empty())
}

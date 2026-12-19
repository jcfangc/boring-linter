use crate::funcs_for_review_workflow_cli::render_source;
use boring_linter::git_worktree::Worktree;
use std::io;
use std::path::{Path, PathBuf};

use boring_linter::{Diagnostic, Severity};
use clap::Args;

use crate::funcs_for_ruff::{RuffFinding, run_ruff};
use crate::{Format, validate_file};

#[derive(Args)]
pub(crate) struct PythonScriptArgs {
    /// Python files explicitly selected as engineering automation scripts.
    #[arg(required = true)]
    files: Vec<PathBuf>,
    /// Ruff executable from the project's tool environment.
    #[arg(long, default_value = "ruff")]
    ruff: PathBuf,
    #[arg(long, value_enum, default_value = "human")]
    format: Format,
}

pub(crate) fn run_python_scripts(args: PythonScriptArgs) -> io::Result<bool> {
    for path in &args.files {
        validate_file(path)?;
        std::fs::read_to_string(path)
            .map_err(|error| io::Error::other(format!("{path:?}: {error}")))?;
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
            "ANN001,ANN002,ANN003,ANN201,ANN202,ANN204,ANN205,ANN206,PLW1510,SIM115",
        ],
    )?;
    results.sort_by(|a, b| {
        (&a.filename, a.location.row, &a.code, &a.message).cmp(&(
            &b.filename,
            b.location.row,
            &b.code,
            &b.message,
        ))
    });
    let current = std::env::current_dir()?;
    let findings: Vec<_> = results
        .iter()
        .map(|result| result.diagnostic(&current))
        .collect();
    let root = Worktree::root().ok();
    render_source(args.format, findings, &current, root.as_deref())
}

impl RuffFinding {
    fn diagnostic(&self, current: &Path) -> Diagnostic<'_> {
        let (rule, remedy) = match self.code.as_str() {
            "PLW1510" => (
                "PYTHON_SCRIPT_SUBPROCESS_CHECK",
                "Use subprocess.run(..., check=True) so command failures raise an exception.",
            ),
            "SIM115" => (
                "PYTHON_SCRIPT_RESOURCE_CONTEXT",
                "Open the file with a context manager so exceptions still trigger cleanup.",
            ),
            _ => (
                "PYTHON_SCRIPT_ANNOTATIONS",
                "Use explicit parameter and return annotations in engineering scripts.",
            ),
        };
        Diagnostic {
            rule,
            path: self
                .filename
                .strip_prefix(current)
                .unwrap_or(&self.filename),
            line: self.location.row.get(),
            severity: Severity::Error,
            cause: format!("Ruff {}: {}", self.code, self.message),
            remedy,
            exemption_reason: None,
        }
    }
}

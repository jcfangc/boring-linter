//! theme: python_scripts_cli
//! Validate explicit script inputs and present the configured Ruff checks as engineering policy findings.

use crate::funcs_for_review_workflow_cli::render_source;
use boring_linter::git_worktree::Worktree;
use std::io;
use std::path::{Path, PathBuf};

use clap::Args;

use crate::funcs_for_ruff::{ruff_path_key, run_ruff};
use crate::{Format, validate_file};

const PYTHON: &str = "py";
const MODE: &[&str] = &[
    "check",
    "--isolated",
    "--ignore-noqa",
    "--select",
    "ANN001,ANN002,ANN003,ANN201,ANN202,ANN204,ANN205,ANN206,PLW1510,SIM115",
];

// Explicit script arguments also support callers outside a Git repository.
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

fn selected_scripts(
    // boring:reason[50] Transfer each retained path to Ruff without cloning the caller’s strings.
    files: Vec<PathBuf>,
    // boring:reason[50] This optional shared borrow is Copy and permits explicit use outside Git repositories.
    root: Option<&Path>,
) -> io::Result<Vec<PathBuf>> {
    let config = root
        .map(|root| crate::check_config::load(root, None, false))
        .transpose()?
        .unwrap_or_default();
    // boring:reason[24] Validate the complete explicit selection before launching Ruff, retaining the original argument spellings.
    let mut selected = Vec::new();
    // Unlike a Git scan, explicit inputs may include external or untracked scripts.
    for path in files {
        // Resolve relative spellings exactly as the Ruff batch deduplicator does.
        let key = ruff_path_key(&path)?;
        // boring:reason[25] The repository's exclusions apply only to paths inside its own root.
        if root
            .and_then(|base| key.strip_prefix(base).ok())
            .is_some_and(|relative| {
                // Match entire directory components to keep similarly named siblings.
                config
                    .skip_directories
                    .iter()
                    .any(|dir| relative.starts_with(dir))
            })
        {
            // Never open excluded fixtures, including malformed Python examples.
            continue;
        }
        validate_file(&path)?;
        // boring:reason[25] An explicit non-Python input is an invocation error.
        if path.extension().is_none_or(|ext| ext != PYTHON) {
            // Preserve the caller's original selector in the diagnostic.
            return Err(io::Error::other(format!(
                "Expected a Python source file: {path:?}"
            )));
        }
        std::fs::read_to_string(&path)
            .map_err(|error| io::Error::other(format!("{path:?}: {error}")))?;
        selected.push(path);
    }
    Ok(selected)
    // boring:reason[51] Each accepted file joins the list only after validation, including the final selector.
}

pub(crate) fn run_python_scripts(
    // boring:reason[50] Consume the parsed selectors so validation can move each selected path into the batch.
    args: PythonScriptArgs,
) -> io::Result<bool> {
    let root = Worktree::root().ok();
    let files = selected_scripts(args.files, root.as_deref())?;
    let mut results = run_ruff(&args.ruff, &files, MODE)?;
    results.sort_by(|a, b| {
        // Sort independently of batch boundaries and Ruff's traversal order.
        let left = &a.location;
        let right = &b.location;
        a.filename
            .cmp(&b.filename)
            .then_with(|| left.row.cmp(&right.row))
            .then_with(|| a.code.cmp(&b.code))
            .then_with(|| a.message.cmp(&b.message))
    });
    let current = std::env::current_dir()?;
    // boring:reason[24] The renderer needs one diagnostic per native finding to match locks and emit a single report.
    let findings = results
        .iter()
        .map(|result| result.diagnostic(&current))
        .collect();
    render_source(args.format, findings, &current, root.as_deref())
    // boring:reason[51] Diagnostic paths borrow the sorted result storage until rendering completes.
}

#[cfg(test)]
mod tests_for_run_python_scripts;

#[cfg(test)]
mod tests_for_selected_scripts;

//! theme: python_scripts_cli
//! Validate explicit script inputs and present the configured Ruff checks as engineering policy findings.

use crate::funcs_for_review_workflow_cli::render_source;
use boring_linter::git_worktree::Worktree;
use std::io;
mod funcs_for_subprocess;
use funcs_for_subprocess::mask_unchecked;
use std::path::{Path, PathBuf};

use clap::Args;

use crate::funcs_for_ruff::{ruff_path_key, run_ruff, run_ruff_input};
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
    // boring:reason[24] Keep one normalized path per selector so stdin and file batches share duplicate handling.
    let mut seen = std::collections::BTreeSet::new();
    // boring:reason[24] Collect all diagnostics before rendering to avoid partial reports on a tool error.
    let mut results = Vec::new();
    // boring:reason[24] Batch unchanged paths together, bounded by the explicit selector count.
    let mut unchanged = Vec::new();
    // Ruff resolves actual imports and local shadowing even for a masked keyword.
    for file in files {
        // boring:reason[25] Equivalent spellings count once across both input modes.
        if !seen.insert(ruff_path_key(&file)?) {
            // Retain the first spelling for reporting.
            continue;
        }
        let source = std::fs::read_to_string(&file)?;
        // boring:reason[25] Preserve native batching when all explicit checks meet the policy.
        let Some(masked) = mask_unchecked(&source, &file)? else {
            // Pass the original file unchanged.
            unchanged.push(file);
            continue;
        };
        results.extend(run_ruff_input(&args.ruff, MODE, &file, &masked)?);
    }
    results.extend(run_ruff(&args.ruff, &unchanged, MODE)?);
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

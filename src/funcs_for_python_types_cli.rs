//! theme: python_types_cli
//! Associate Ruff Any diagnostics with the exact Python files selected from the worktree.

use crate::funcs_for_review_workflow_cli::render_source;
use std::fs;
use std::io;
use std::path::Path;

use boring_linter::git_worktree::Worktree;

use boring_linter::{Diagnostic, Severity};

use crate::funcs_for_ruff::run_ruff;
use crate::{Format, human_path, validate_file};

pub(crate) fn run_python_types(
    tree: &Worktree,
    // boring:reason[50] Format is a Copy enum passed to the shared renderer.
    format: Format,
    ruff: &Path,
) -> io::Result<bool> {
    const PYTHON: &str = "py";
    const MODE: &[&str] = &["check", "--isolated", "--ignore-noqa", "--select", "ANN401"];
    const RULE: &str = "PYTHON_ANY_TYPE";
    const REMEDY: &str =
        "Use a concrete type or validate and narrow the input at the data boundary.";
    // boring:reason[24] Ruff receives one validated absolute path for each selected Python source, then batches by argument size.
    let files = tree
        .sources
        .iter()
        .filter(|path| path.extension().is_some_and(|ext| ext == PYTHON))
        .map(|path| {
            // Validate every input before starting the first batch.
            let full = tree.root.join(path);
            validate_file(&full)
                .and_then(|()| fs::read_to_string(&full))
                .map_err(|error| io::Error::other(format!("{}: {error}", human_path(path))))?;
            Ok(full)
        })
        .collect::<io::Result<Vec<_>>>()?;
    // Running Ruff with no file arguments would inspect unrelated sources.
    if files.is_empty() {
        // The renderer must still check for stale lock entries.
        return render_source(format, Default::default(), &tree.root, Some(&tree.root));
    }
    let reports = run_ruff(ruff, &files, MODE)?;
    // boring:reason[24] Merge diagnostics across Ruff batches and sort by source location before rendering.
    let mut findings: Vec<_> = reports
        .iter()
        .map(|item| {
            // Convert one-based Ruff positions without losing the original file identity.
            let location = &item.location;
            Diagnostic {
                rule: RULE,
                path: item
                    .filename
                    .strip_prefix(&tree.root)
                    .unwrap_or(&item.filename),
                line: location.row.get(),
                severity: Severity::Review,
                cause: format!("Ruff {}: {}", item.code, item.message),
                remedy: REMEDY,
                exemption_reason: None,
            }
        })
        .collect();
    findings.sort_by(|a, b| {
        // Stabilize output across Ruff batches before resolving file-specific exemptions.
        a.path
            .cmp(b.path)
            .then_with(|| a.line.cmp(&b.line))
            .then_with(|| a.rule.cmp(b.rule))
    });
    render_source(format, findings, &tree.root, Some(&tree.root))
    // boring:reason[51] Sorting is the only mutation before the renderer takes ownership.
}

#[cfg(test)]
mod tests_for_run_python_types;

//! theme: single_domain_cli
//! Validate the manifest and report the crate boundaries of the single domain under review.

use crate::funcs_for_review_workflow_cli::render_source;
use boring_linter::git_worktree::Worktree;
use std::io;

use boring_linter::rust::domain_wrappers;
use boring_linter::{Diagnostic, Severity};

use crate::Format;

const RULE: &str = "RUST_DOMAIN_WRAPPER";
const REMEDY: &str = "Review whether the module provides a meaningful boundary or the owner types can be declared directly.";

pub(crate) fn run_single_domain_layout(
    manifest: &std::path::Path,
    // boring:reason[50] Format is Copy and the renderer consumes the selection.
    format: Format,
) -> io::Result<bool> {
    let wrappers = domain_wrappers(manifest)?;
    let current = std::env::current_dir()?;
    // boring:reason[24] The renderer takes ownership of one finding per wrapper to apply approvals and append stale records before output.
    let findings: Vec<_> = wrappers
        .iter()
        .map(|wrapper| Diagnostic {
            rule: RULE,
            path: wrapper.path.strip_prefix(&current).unwrap_or(&wrapper.path),
            line: wrapper.line,
            severity: Severity::Review,
            cause: format!(
                "Single-domain crate entry declares the top-level module {:?}.",
                wrapper.name
            ),
            remedy: REMEDY,
            exemption_reason: None,
        })
        .collect();
    let root = Worktree::root().ok();
    render_source(format, findings, &current, root.as_deref())
}

#[cfg(test)]
mod tests_for_run_single_domain_layout;

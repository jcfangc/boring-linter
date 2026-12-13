use crate::funcs_for_review_workflow_cli::render_source;
use boring_linter::git_worktree::Worktree;
use std::io;

use boring_linter::rust::domain_wrappers;
use boring_linter::{Diagnostic, Severity};

use crate::Format;

pub(crate) fn run_single_domain_layout(
    manifest: &std::path::Path,
    format: Format,
) -> io::Result<bool> {
    let wrappers = domain_wrappers(manifest)?;
    let current = std::env::current_dir()?;
    let findings: Vec<_> = wrappers.iter().map(|wrapper| Diagnostic {
        rule: "RUST_DOMAIN_WRAPPER",
        path: wrapper.path.strip_prefix(&current).unwrap_or(&wrapper.path),
        line: wrapper.line,
        severity: Severity::Review,
        cause: format!("Single-domain crate entry declares the top-level module {:?}.", wrapper.name),
        remedy: "Review whether the module provides a meaningful boundary or the owner types can be declared directly.",
        exemption_reason: None,
    }).collect();
    let root = Worktree::root().ok();
    render_source(format, findings, &current, root.as_deref())
}

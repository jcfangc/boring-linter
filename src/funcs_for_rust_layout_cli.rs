use std::fs;
use std::io;
use std::path::PathBuf;

use boring_linter::git_worktree::Worktree;
use boring_linter::rust::{check_type_layout, is_type_owner};
use boring_linter::{Diagnostic, Severity};

use crate::{Format, human_path, render, validate_file};

pub(crate) fn run_rust_layout(files: &[PathBuf], format: Format) -> io::Result<bool> {
    let worktree = Worktree::discover((!files.is_empty()).then_some(files))?;
    let mut findings = Vec::new();
    for path in worktree.sources.iter().filter(|path| is_type_owner(path)) {
        let full_path = worktree.root.join(path);
        let checked = (|| {
            validate_file(&full_path)?;
            let source = fs::read_to_string(full_path)?;
            check_type_layout(&worktree.root, path, &source)
        })();
        findings.extend(
            checked.map_err(|error| io::Error::other(format!("{}: {error}", human_path(path))))?,
        );
    }
    render(io::stdout().lock(), format, &findings)?;
    Ok(!findings.is_empty())
}

pub(crate) fn run_single_domain_layout(
    manifest: &std::path::Path,
    format: Format,
) -> io::Result<bool> {
    validate_file(manifest)?;
    let wrappers = boring_linter::rust::domain_wrappers(&fs::canonicalize(manifest)?)?;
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
    render(io::stdout().lock(), format, &findings)?;
    Ok(!findings.is_empty())
}

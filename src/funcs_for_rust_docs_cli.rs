use std::fs;
use std::io;
use std::path::Path;

use boring_linter::rust::manifests_missing_docs;
use boring_linter::{Diagnostic, Severity};

use crate::{Format, render, validate_file};

pub(crate) fn run_rust_docs(manifest: &Path, format: Format) -> io::Result<bool> {
    validate_file(manifest)?;
    let path = fs::canonicalize(manifest)?;
    let manifests = manifests_missing_docs(&path)?;
    let current = std::env::current_dir()?;
    let findings: Vec<_> = manifests.iter().map(|manifest| Diagnostic {
        rule: "RUST_MISSING_DOCS",
        path: manifest.strip_prefix(&current).unwrap_or(manifest),
        line: 1,
        severity: Severity::Error,
        cause: "Cargo configuration must explicitly enable Rust's missing_docs lint for this package.".into(),
        remedy: "Set missing_docs to warn, deny, or forbid under [lints.rust], or inherit an enabled [workspace.lints.rust] with [lints] workspace = true. Remove deprecated missing-docs spelling and use deny or forbid if warnings are allowed.",
        exemption_reason: None,
    }).collect();
    render(io::stdout().lock(), format, &findings)?;
    Ok(!findings.is_empty())
}

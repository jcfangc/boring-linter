use std::fs;
use std::io;

use boring_linter::rust::domain_wrappers;
use boring_linter::{Diagnostic, Severity};

use crate::{Format, render, validate_file};

pub(crate) fn run_single_domain_layout(
    manifest: &std::path::Path,
    format: Format,
) -> io::Result<bool> {
    validate_file(manifest)?;
    let wrappers = domain_wrappers(&fs::canonicalize(manifest)?)?;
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

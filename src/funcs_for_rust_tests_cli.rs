use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use boring_linter::rust::has_proptest_dependency;
use boring_linter::{Diagnostic, Severity};
use clap::Args;

use crate::{Format, render, validate_file};

#[derive(Args)]
pub(crate) struct RustTestArgs {
    /// Cargo package manifest selected for property testing.
    #[arg(default_value = "Cargo.toml")]
    manifest: PathBuf,
    #[arg(long, value_enum, default_value = "human")]
    format: Format,
}

pub(crate) fn run_rust_tests(args: RustTestArgs) -> io::Result<bool> {
    let manifest: &Path = &args.manifest;
    validate_file(manifest)?;
    let missing = !has_proptest_dependency(&fs::canonicalize(manifest)?)?;
    let findings: Vec<_> = missing
        .then(|| Diagnostic {
            rule: "RUST_PROPTEST_DEPENDENCY",
            path: manifest,
            line: 1,
            severity: Severity::Error,
            cause: "The selected Cargo package declares no runtime or dev dependency on proptest."
                .into(),
            remedy: "Declare proptest in this package, usually under [dev-dependencies].",
            exemption_reason: None,
        })
        .into_iter()
        .collect();
    render(io::stdout().lock(), args.format, &findings)?;
    Ok(missing)
}

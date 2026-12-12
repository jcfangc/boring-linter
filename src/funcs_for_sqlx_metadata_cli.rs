use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use boring_linter::rust::{check_sqlx_metadata, sqlx_workspace_root};
use boring_linter::{Diagnostic, Severity};
use clap::Args;

use crate::{Format, render, validate_file};

#[derive(Args)]
pub(crate) struct SqlxMetadataArgs {
    #[arg(default_value = "Cargo.toml")]
    manifest: PathBuf,
    /// Run SQLx's native check against BORING_LINTER_SQLX_TEST_DATABASE_URL.
    #[arg(long)]
    prepare_check: bool,
    /// Select Cargo features for the native check.
    #[arg(long, requires = "prepare_check", conflicts_with = "all_features")]
    features: Option<String>,
    #[arg(long, requires = "prepare_check")]
    all_features: bool,
    #[arg(long, requires = "prepare_check")]
    no_default_features: bool,
    #[arg(long, value_enum, default_value = "human")]
    format: Format,
}

pub(crate) fn run_sqlx_metadata(args: SqlxMetadataArgs) -> io::Result<bool> {
    validate_file(&args.manifest)?;
    let workspace = sqlx_workspace_root(&args.manifest)?;
    let findings = check_sqlx_metadata(&workspace)?;
    if args.prepare_check && findings.is_empty() {
        prepare_check(&workspace, &args)?;
    }
    let current = std::env::current_dir()?;
    let diagnostics: Vec<_> = findings.iter().map(|finding| Diagnostic {
        rule: "SQLX_OFFLINE_METADATA",
        path: finding.path.strip_prefix(&current).unwrap_or(&finding.path),
        line: 1,
        severity: Severity::Error,
        cause: finding.cause.into(),
        remedy: "Generate query metadata at the workspace root with cargo sqlx prepare --workspace -- --all-targets and add it to Git.",
        exemption_reason: None,
    }).collect();
    render(io::stdout().lock(), args.format, &diagnostics)?;
    Ok(!diagnostics.is_empty())
}

fn prepare_check(workspace: &Path, args: &SqlxMetadataArgs) -> io::Result<()> {
    const TEST_DATABASE: &str = "BORING_LINTER_SQLX_TEST_DATABASE_URL";
    let database = std::env::var_os(TEST_DATABASE)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| io::Error::other(format!("{TEST_DATABASE} must point to the temporary database created from the current migrations")))?;
    let mut command = Command::new("cargo");
    command
        .current_dir(workspace)
        .args([
            "sqlx",
            "prepare",
            "--check",
            "--workspace",
            "--no-dotenv",
            "--",
            "--all-targets",
        ])
        .env("DATABASE_URL", database)
        .env("SQLX_OFFLINE", "false")
        // Preserve JSON stdout and keep native build output, which can include
        // database connection details, out of the linter's output.
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    if let Some(features) = &args.features {
        command.arg("--features").arg(features);
    }
    if args.all_features {
        command.arg("--all-features");
    }
    if args.no_default_features {
        command.arg("--no-default-features");
    }
    let status = command.status()?;
    if !status.success() {
        return Err(io::Error::other(format!(
            "cargo sqlx prepare --check failed ({status}). Run the native command in the temporary database environment for details."
        )));
    }
    Ok(())
}

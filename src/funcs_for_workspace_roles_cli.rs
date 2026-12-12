use std::io;
use std::path::PathBuf;

use boring_linter::rust::{WorkspaceRole, check_workspace_roles};
use boring_linter::{Diagnostic, Severity};
use clap::Args;

use crate::{Format, render, validate_file};

#[derive(Args)]
pub(crate) struct WorkspaceRoleArgs {
    /// Cargo workspace or member manifest.
    #[arg(default_value = "Cargo.toml")]
    manifest: PathBuf,
    /// Common protocol or checking package, by Cargo package name.
    #[arg(long, required = true)]
    common: Vec<String>,
    /// Language backend package, by Cargo package name.
    #[arg(long, required = true)]
    backend: Vec<String>,
    /// CLI package, by Cargo package name.
    #[arg(long, required = true)]
    cli: Vec<String>,
    #[arg(long, value_enum, default_value = "human")]
    format: Format,
}

pub(crate) fn run_workspace_roles(args: WorkspaceRoleArgs) -> io::Result<bool> {
    validate_file(&args.manifest)?;
    let assignments = args
        .common
        .into_iter()
        .map(|name| (name, WorkspaceRole::Common))
        .chain(
            args.backend
                .into_iter()
                .map(|name| (name, WorkspaceRole::Backend)),
        )
        .chain(args.cli.into_iter().map(|name| (name, WorkspaceRole::Cli)));
    let dependencies = check_workspace_roles(&args.manifest, assignments)?;
    let current = std::env::current_dir()?;
    let findings: Vec<_> = dependencies.iter().map(|edge| Diagnostic {
        rule: "RUST_WORKSPACE_ROLE_DEPENDENCY",
        path: edge.manifest.strip_prefix(&current).unwrap_or(&edge.manifest),
        line: 1,
        severity: Severity::Review,
        cause: format!(
            "Workspace package {:?} ({:?}) declares a normal path dependency on {:?} ({:?}).",
            edge.from, edge.from_role, edge.to, edge.to_role
        ),
        remedy: "Keep common checks independent of backends and CLI packages. Have the CLI dispatch to the common code and backends.",
        exemption_reason: None,
    }).collect();
    render(io::stdout().lock(), args.format, &findings)?;
    Ok(!findings.is_empty())
}

use std::io;
use std::path::PathBuf;

use boring_linter::rust::check_migrations;
use boring_linter::{Diagnostic, Severity};
use clap::Args;

use crate::{Format, render};

#[derive(Args)]
pub(crate) struct MigrationArgs {
    /// Tag or commit representing the applied migrations.
    #[arg(long)]
    baseline: String,
    /// Migration directory relative to the Git worktree root.
    #[arg(long)]
    directory: PathBuf,
    /// Require later SQLx numeric versions and one file per version and direction.
    #[arg(long)]
    sqlx_order: bool,
    #[arg(long, value_enum, default_value = "human")]
    format: Format,
}

pub(crate) fn run_migrations(args: MigrationArgs) -> io::Result<bool> {
    let findings = check_migrations(&args.directory, &args.baseline, args.sqlx_order)?;
    let diagnostics: Vec<_> = findings
        .iter()
        .map(|finding| Diagnostic {
            rule: finding.rule,
            path: &finding.path,
            line: 1,
            severity: Severity::Error,
            cause: finding.cause.clone(),
            remedy: if finding.rule == "SQLX_MIGRATION_VERSION_COLLISION" {
                "Use a distinct version for each new migration, sharing it only between its forward and rollback files."
            } else {
                "Keep the applied files and put new changes in a later migration."
            },
            exemption_reason: None,
        })
        .collect();
    render(io::stdout().lock(), args.format, &diagnostics)?;
    Ok(!diagnostics.is_empty())
}

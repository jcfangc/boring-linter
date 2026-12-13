use crate::funcs_for_review_workflow_cli::render_source;
use std::fs;
use std::io;
use std::path::PathBuf;

use boring_linter::git_worktree::Worktree;
use boring_linter::rust::review_static_runtime_queries;
use clap::Args;

use crate::{Format, human_path, validate_file};

#[derive(Args)]
pub(crate) struct SqlxQueryArgs {
    files: Vec<PathBuf>,
    #[arg(long, value_enum, default_value = "human")]
    format: Format,
}

pub(crate) fn run_sqlx_queries(args: SqlxQueryArgs) -> io::Result<bool> {
    let worktree = Worktree::discover((!args.files.is_empty()).then_some(args.files.as_slice()))?;
    let mut findings = Vec::new();
    for path in worktree
        .sources
        .iter()
        .filter(|path| path.extension().is_some_and(|ext| ext == "rs"))
    {
        let full_path = worktree.root.join(path);
        let checked = (|| {
            validate_file(&full_path)?;
            let source = fs::read_to_string(full_path)?;
            review_static_runtime_queries(path, &source).map_err(io::Error::other)
        })();
        findings.extend(
            checked.map_err(|error| io::Error::other(format!("{}: {error}", human_path(path))))?,
        );
    }
    render_source(args.format, findings, &worktree.root, Some(&worktree.root))
}

//! theme: sqlx_queries_cli
//! Match explicit Rust SQLx query sites to their source locations for a standalone review.

use crate::source_selection;
use std::io;
use std::path::PathBuf;

use boring_linter::rust::review_sqlx_queries;
use clap::Args;

use crate::Format;

const RUST: &str = "rs";

// Keep the legacy command’s positional selectors and output format.
#[derive(Args)]
pub(crate) struct SqlxQueryArgs {
    files: Vec<PathBuf>,
    #[arg(long, value_enum, default_value = "human")]
    format: Format,
}

pub(crate) fn run_sqlx_queries(
    // boring:reason[50] Transfer the resolved repository root into the worktree without duplicating its path.
    root: PathBuf,
    args: &SqlxQueryArgs,
) -> io::Result<bool> {
    let tree = source_selection::discover(root, &args.files)?;
    source_selection::run(
        &tree,
        args.format,
        |path| path.extension().is_some_and(|ext| ext == RUST),
        |path, source| {
            // Preserve the SQLx syntax error for the common path-aware renderer.
            review_sqlx_queries(path, source).map_err(io::Error::other)
        },
    )
}

#[cfg(test)]
mod tests_for_run_sqlx_queries;

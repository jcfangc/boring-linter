use crate::funcs_for_review_workflow_cli::render_source;
use std::fs;
use std::io;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};

use boring_linter::Diagnostic;

use boring_linter::git_worktree::Worktree;
use clap::Args;

use crate::{Format, human_path, validate_file};

pub(crate) const DEFAULT_DEPTH: usize = 2;

#[derive(Args)]
pub(crate) struct NestingArgs {
    files: Vec<PathBuf>,
    /// Maximum control-flow depth before reporting a review finding.
    #[arg(long, default_value_t = NonZeroUsize::new(DEFAULT_DEPTH).unwrap())]
    max_depth: NonZeroUsize,
    #[arg(long, value_enum, default_value = "human")]
    format: Format,
}

pub(crate) fn run_nesting(args: NestingArgs) -> io::Result<bool> {
    let worktree = Worktree::discover((!args.files.is_empty()).then_some(args.files.as_slice()))?;
    let mut findings = Vec::new();
    for path in worktree
        .sources
        .iter()
        .filter(|path| !boring_linter::git_worktree::is_sql(path))
    {
        let full_path = worktree.root.join(path);
        let checked = (|| {
            validate_file(&full_path)?;
            let source = fs::read_to_string(full_path)?;
            source_nesting(path, &source, args.max_depth.get())
        })();
        findings.extend(
            checked.map_err(|error| io::Error::other(format!("{}: {error}", human_path(path))))?,
        );
    }
    render_source(args.format, findings, &worktree.root, Some(&worktree.root))
}

pub(crate) fn source_nesting<'a>(
    path: &'a Path,
    source: &str,
    limit: usize,
) -> io::Result<Vec<Diagnostic<'a>>> {
    if path.extension().is_some_and(|ext| ext == "py") {
        boring_linter::python::check_nesting(path, source, limit).map_err(io::Error::other)
    } else {
        boring_linter::rust::check_nesting(path, source, limit).map_err(io::Error::other)
    }
}

pub(crate) fn default_source_nesting<'a>(
    path: &'a Path,
    source: &str,
) -> io::Result<Vec<Diagnostic<'a>>> {
    source_nesting(path, source, DEFAULT_DEPTH)
}

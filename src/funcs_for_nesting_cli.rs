//! theme: nesting_cli
//! Apply one requested depth to both language visitors and report findings in source order.

use crate::source_selection;
use std::io;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};

use boring_linter::Diagnostic;

use boring_linter::git_worktree::Worktree;
use clap::Args;

use crate::Format;

pub(crate) const DEFAULT_DEPTH: usize = 2;

const PYTHON: &str = "py";

// One explicit limit applies to both parsers.
#[derive(Args)]
pub(crate) struct NestingArgs {
    pub(crate) files: Vec<PathBuf>,
    /// Maximum control-flow depth before reporting a review finding.
    #[arg(long, default_value_t = NonZeroUsize::new(DEFAULT_DEPTH).unwrap())]
    max_depth: NonZeroUsize,
    #[arg(long, value_enum, default_value = "human")]
    format: Format,
}

pub(crate) fn run_nesting(tree: &Worktree, args: &NestingArgs) -> io::Result<bool> {
    source_selection::run(
        tree,
        args.format,
        |_| true,
        |path, source| {
            // Respect the caller's explicit limit for both source languages.
            source_nesting(path, source, args.max_depth.get())
        },
    )
}

pub(crate) fn source_nesting<'a>(
    path: &'a Path,
    source: &str,
    limit: usize,
) -> io::Result<Vec<Diagnostic<'a>>> {
    // Choose the parser from the selected source extension.
    if path.extension().is_some_and(|ext| ext == PYTHON) {
        // Python suites use indentation rather than braces.
        boring_linter::python::check_nesting(path, source, limit).map_err(io::Error::other)
    // SQL was excluded by the common source selection.
    } else {
        // Rust nesting follows expression and statement blocks.
        boring_linter::rust::check_nesting(path, source, limit).map_err(io::Error::other)
    }
}

pub(crate) fn default_source_nesting<'a>(
    path: &'a Path,
    source: &str,
) -> io::Result<Vec<Diagnostic<'a>>> {
    source_nesting(path, source, DEFAULT_DEPTH)
}

#[cfg(test)]
mod tests_for_default_source_nesting;

#[cfg(test)]
mod tests_for_run_nesting;

#[cfg(test)]
mod tests_for_source_nesting;

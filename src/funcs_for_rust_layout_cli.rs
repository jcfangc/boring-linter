//! theme: rust_layout_cli
//! Inspect Rust test modules in all sources and type ownership only in named owner files.

use crate::source_selection;
use std::io;

use boring_linter::git_worktree::Worktree;
use boring_linter::rust::check_type_layout;

use crate::Format;

const RS: &str = "rs";

pub(crate) fn run_rust_layout(
    tree: &Worktree,
    // boring:reason[50] Format is a Copy enum passed to the shared renderer.
    format: Format,
) -> io::Result<bool> {
    source_selection::run(
        tree,
        format,
        |path| path.extension().is_some_and(|ext| ext == RS),
        check_type_layout,
    )
}

#[cfg(test)]
mod tests_for_run_rust_layout;

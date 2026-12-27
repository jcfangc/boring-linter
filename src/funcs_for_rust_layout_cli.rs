//! theme: rust_layout_cli
//! Check Rust type owner declarations against the filenames selected by the caller.

use crate::source_selection;
use std::io;

use boring_linter::git_worktree::Worktree;
use boring_linter::rust::{check_type_layout, is_type_owner};

use crate::Format;

pub(crate) fn run_rust_layout(
    tree: &Worktree,
    // boring:reason[50] Format is a Copy enum passed to the shared renderer.
    format: Format,
) -> io::Result<bool> {
    source_selection::run(tree, format, is_type_owner, check_type_layout)
}

#[cfg(test)]
mod tests_for_run_rust_layout;

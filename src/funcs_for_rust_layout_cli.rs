use std::fs;
use std::io;
use std::path::PathBuf;

use boring_linter::git_worktree::Worktree;
use boring_linter::rust::{check_type_layout, is_type_owner};

use crate::{Format, human_path, render, validate_file};

pub(crate) fn run_rust_layout(files: &[PathBuf], format: Format) -> io::Result<bool> {
    let worktree = Worktree::discover((!files.is_empty()).then_some(files))?;
    let mut findings = Vec::new();
    for path in worktree.sources.iter().filter(|path| is_type_owner(path)) {
        let full_path = worktree.root.join(path);
        let checked = (|| {
            validate_file(&full_path)?;
            let source = fs::read_to_string(full_path)?;
            check_type_layout(&worktree.root, path, &source)
        })();
        findings.extend(
            checked.map_err(|error| io::Error::other(format!("{}: {error}", human_path(path))))?,
        );
    }
    render(io::stdout().lock(), format, &findings)?;
    Ok(!findings.is_empty())
}

//! Select repository sources once for standalone commands before reading or invoking tools.
use crate::{Format, funcs_for_review_workflow_cli::render_source, human_path, validate_file};
use boring_linter::{
    Diagnostic,
    git_worktree::{Worktree, is_sql},
};
use std::io;
use std::path::{Path, PathBuf};

pub(crate) fn discover(
    // boring:reason[50] Move the resolved root into the worktree after reading its configuration.
    root: PathBuf,
    files: &[PathBuf],
) -> io::Result<Worktree> {
    let config = crate::check_config::load(&root, None, false)?;
    let selectors = (!files.is_empty()).then_some(files);
    Worktree::discover_outside(root, selectors, &config.skip_directories)
}

pub(crate) fn run(
    tree: &Worktree,
    // boring:reason[50] Format is a Copy enum forwarded to the renderer.
    format: Format,
    // boring:reason[50] The command moves its local selection closure into this traversal.
    accept: impl Fn(&Path) -> bool,
    // boring:reason[50] The callback belongs to this invocation and may capture command settings.
    check: impl for<'a> Fn(&'a Path, &str) -> io::Result<Vec<Diagnostic<'a>>>,
) -> io::Result<bool> {
    // boring:reason[24] Rendering applies lock decisions to one ordered result across all selected files.
    let mut findings = Vec::new();
    // SQL statements have a separate parser and never enter these Rust and Python visitors.
    for path in tree
        .sources
        .iter()
        .filter(|path| !is_sql(path) && accept(path))
    {
        // Read only files accepted by both discovery and the command's language filter.
        let full = tree.root.join(path);
        let checked = validate_file(&full)
            .and_then(|()| std::fs::read_to_string(&full))
            .and_then(|text| check(path, &text));
        findings
            .extend(checked.map_err(|e| io::Error::other(format!("{}: {e}", human_path(path))))?);
    }
    render_source(format, findings, &tree.root, Some(&tree.root))
    // boring:reason[51] The final file may contribute findings before the renderer consumes the list.
}

#[cfg(test)]
mod tests_for_discover;
#[cfg(test)]
mod tests_for_run;

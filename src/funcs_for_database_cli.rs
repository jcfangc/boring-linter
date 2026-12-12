use std::fs::File;
use std::io::{self, BufReader};
use std::path::Path;

use boring_linter::git_worktree::Worktree;
use boring_linter::rust::{DatabaseConfig, check_operation};

use crate::{Format, human_path, render, validate_file};

pub(crate) fn run_db(manifest: &Path, format: Format) -> io::Result<bool> {
    let checked = (|| {
        validate_file(manifest)?;
        let config: DatabaseConfig =
            serde_json::from_reader(BufReader::new(File::open(manifest)?))?;
        config.layouts()
    })();
    let layouts =
        checked.map_err(|error| io::Error::other(format!("{}: {error}", human_path(manifest))))?;
    let root = Worktree::root()?;
    let selected: Vec<_> = layouts
        .iter()
        .flat_map(|entry| std::iter::once(entry.source.as_path()).chain(entry.test_candidate()))
        .map(|path| root.join(path))
        .collect();
    let worktree = Worktree::discover_at(root, Some(&selected))?;
    let mut diagnostics = Vec::new();
    for operation in &layouts {
        diagnostics.extend(check_operation(
            operation,
            &worktree.sources,
            &worktree.root,
        )?);
    }
    render(io::stdout().lock(), format, &diagnostics)?;
    Ok(!diagnostics.is_empty())
}

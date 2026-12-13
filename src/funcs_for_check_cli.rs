use crate::funcs_for_review_workflow_cli::{render_source, render_staged};
use std::fs::{self, File};
use std::io::{self, BufReader};
use std::path::{Path, PathBuf};

use boring_linter::git_worktree::{StagedFiles, Worktree};
use boring_linter::{Config, Diagnostic};

use crate::{Format, human_path, validate_file};

fn configured_files(path: &Path) -> io::Result<Vec<PathBuf>> {
    let config: Config = serde_json::from_reader(BufReader::new(File::open(path)?))?;
    let base = path.parent().unwrap_or(Path::new(""));
    Ok(config
        .files
        .into_iter()
        .map(|file| base.join(file))
        .collect())
}

pub(crate) fn run_check(
    mut files: Vec<PathBuf>,
    config: Option<PathBuf>,
    format: Format,
    staged: bool,
) -> io::Result<bool> {
    let restrict = !files.is_empty() || config.is_some();
    if let Some(path) = config {
        files.extend(
            configured_files(&path)
                .map_err(|err| io::Error::other(format!("{}: {err}", human_path(&path))))?,
        );
    }
    let selectors = restrict.then_some(files.as_slice());
    let mut diagnostics = Vec::new();
    if staged {
        let index = StagedFiles::discover(selectors)?;
        let root = Worktree::root()?;
        for entry in &index.sources {
            let checked = (|| {
                let source = index.read(entry)?;
                check_source(
                    &entry.path,
                    str::from_utf8(&source).map_err(io::Error::other)?,
                    &mut diagnostics,
                )
            })();
            checked
                .map_err(|err| io::Error::other(format!("{}: {err}", human_path(&entry.path))))?;
        }
        render_staged(format, diagnostics, &root, &index)
    } else {
        let worktree = Worktree::discover(selectors)?;
        for path in &worktree.sources {
            let full_path = worktree.root.join(path);
            let checked = (|| {
                validate_file(&full_path)?;
                let source = fs::read_to_string(&full_path)?;
                check_source(path, &source, &mut diagnostics)
            })();
            checked.map_err(|err| io::Error::other(format!("{}: {err}", human_path(path))))?;
        }
        render_source(format, diagnostics, &worktree.root, Some(&worktree.root))
    }
}

fn check_source<'a>(
    path: &'a Path,
    source: &str,
    findings: &mut Vec<Diagnostic<'a>>,
) -> io::Result<()> {
    findings.extend(crate::funcs_for_nesting_cli::source_nesting(
        path, source, 2,
    )?);
    Ok(())
}

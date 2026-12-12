use std::fs::{self, File};
use std::io::{self, BufReader};
use std::path::{Path, PathBuf};

use boring_linter::general::check_length;
use boring_linter::git_worktree::{StagedFiles, Worktree};
use boring_linter::python::check_type_ignores;
use boring_linter::{Config, Diagnostic, Severity};

use crate::{Format, human_path, render, validate_file};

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
    reason: Option<String>,
    staged: bool,
) -> io::Result<bool> {
    let reason = reason.as_deref().map(str::trim);
    if reason.is_some_and(|text| !text.chars().any(is_reason_text)) {
        return Err(io::Error::other(
            "--reason must contain a visible letter or number",
        ));
    }
    let restrict = !files.is_empty() || config.is_some();
    if let Some(path) = config {
        files.extend(
            configured_files(&path)
                .map_err(|err| io::Error::other(format!("{}: {err}", human_path(&path))))?,
        );
    }
    let selectors = restrict.then_some(files.as_slice());
    let mut diagnostics = Vec::new();
    let index;
    let worktree;
    if staged {
        index = StagedFiles::discover(selectors)?;
        for entry in &index.sources {
            let checked = (|| {
                let source = index.read(entry)?;
                check_buffered_source(&entry.path, &source, reason, &mut diagnostics)
            })();
            checked
                .map_err(|err| io::Error::other(format!("{}: {err}", human_path(&entry.path))))?;
        }
    } else {
        worktree = Worktree::discover(selectors)?;
        for path in &worktree.sources {
            let full_path = worktree.root.join(path);
            let checked = (|| {
                validate_file(&full_path)?;
                if path.extension().is_some_and(|extension| extension == "py") {
                    let source = fs::read(&full_path)?;
                    check_buffered_source(path, &source, reason, &mut diagnostics)?;
                } else {
                    diagnostics.extend(check_length(
                        path,
                        BufReader::new(File::open(&full_path)?),
                        reason,
                    )?);
                }
                Ok::<(), io::Error>(())
            })();
            checked.map_err(|err| io::Error::other(format!("{}: {err}", human_path(path))))?;
        }
    }
    render(io::stdout().lock(), format, &diagnostics)?;
    Ok(diagnostics
        .iter()
        .any(|item| !matches!(item.severity, Severity::Exempt)))
}

fn check_buffered_source<'a>(
    path: &'a Path,
    source: &[u8],
    reason: Option<&'a str>,
    diagnostics: &mut Vec<Diagnostic<'a>>,
) -> io::Result<()> {
    diagnostics.extend(check_length(path, source, reason)?);
    if path.extension().is_some_and(|extension| extension == "py") {
        let source = str::from_utf8(source).map_err(io::Error::other)?;
        diagnostics.extend(
            check_type_ignores(path, source)
                .map_err(|error| io::Error::other(format!("{error:?}")))?,
        );
    }
    Ok(())
}

fn is_reason_text(character: char) -> bool {
    // Unicode classifies Hangul fillers as letters although they render blank.
    character.is_alphanumeric()
        && !matches!(character, '\u{115f}' | '\u{1160}' | '\u{3164}' | '\u{ffa0}')
}

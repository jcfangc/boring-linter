use std::path::{Component, Path, PathBuf};
use std::{fs, io};

use crate::git_worktree::{Worktree, git, is_worktree_file, nul_paths};

pub struct MigrationFinding {
    pub path: PathBuf,
    pub rule: &'static str,
    pub cause: String,
}

pub fn check_migrations(
    directory: &Path,
    baseline: &str,
    sqlx_order: bool,
) -> io::Result<Vec<MigrationFinding>> {
    let root = Worktree::root()?;
    let directory = repository_directory(directory)?;
    let commit = git(
        &root,
        &[
            "rev-parse",
            "--verify",
            "--end-of-options",
            &format!("{baseline}^{{commit}}"),
        ],
        &[],
    )?;
    let commit = str::from_utf8(&commit)
        .map_err(io::Error::other)?
        .trim_end();
    let applied = scoped_paths(
        &root,
        &directory,
        &["ls-tree", "-r", "-z", "--name-only", commit],
    )?;
    let current = scoped_paths(
        &root,
        &directory,
        &[
            "ls-files",
            "-z",
            "--cached",
            "--others",
            "--exclude-standard",
        ],
    )?;
    if applied.is_empty() && current.is_empty() && !root.join(&directory).is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            format!("migration directory not found: {directory:?}"),
        ));
    }
    let worktree_changes = scoped_paths(
        &root,
        &directory,
        &[
            "diff",
            "--no-ext-diff",
            "--no-renames",
            "--name-only",
            "-z",
            commit,
        ],
    )?;
    let staged_changes = scoped_paths(
        &root,
        &directory,
        &[
            "diff",
            "--cached",
            "--no-ext-diff",
            "--no-renames",
            "--name-only",
            "-z",
            commit,
        ],
    )?;

    let mut findings = Vec::new();
    let highest_version = applied.iter().filter_map(|path| sqlx_version(path)).max();
    for path in &applied {
        if worktree_changes.contains(path)
            || staged_changes.contains(path)
            || !matches_baseline_file(&root, commit, path)?
        {
            findings.push(MigrationFinding {
                path: path.clone(),
                rule: "MIGRATION_IMMUTABLE",
                cause: format!(
                    "A migration from baseline {commit} was edited, removed, or renamed."
                ),
            });
        }
    }
    if sqlx_order && let Some(highest) = highest_version {
        for path in current.difference(&applied) {
            if let Some(version) = sqlx_version(path)
                && version <= highest
            {
                findings.push(MigrationFinding {
                    path: path.clone(),
                    rule: "SQLX_MIGRATION_ORDER",
                    cause: format!("New migration version {version} must be greater than applied version {highest}."),
                });
            }
        }
    }
    findings.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(findings)
}

fn matches_baseline_file(root: &Path, commit: &str, path: &Path) -> io::Result<bool> {
    if !is_worktree_file(root, path)? {
        return Ok(false);
    }
    // Git's worktree diff may skip entries marked assume-unchanged or skip-worktree.
    let object = format!("{commit}:{}", path.display());
    let expected = git(root, &["cat-file", "blob", &object], &[])?;
    let actual = fs::read(root.join(path))?;
    Ok(actual == expected)
}

fn repository_directory(path: &Path) -> io::Result<PathBuf> {
    let mut normalized = PathBuf::new();
    for part in path.components() {
        match part {
            Component::Normal(name) => normalized.push(name),
            Component::CurDir => {}
            _ => {
                return Err(io::Error::other(
                    "migration directory must be relative to the Git root and must not contain ..",
                ));
            }
        }
    }
    if normalized.as_os_str().is_empty() {
        return Err(io::Error::other(
            "provide a migration directory relative to the Git root",
        ));
    }
    Ok(normalized)
}

fn scoped_paths(
    root: &Path,
    directory: &Path,
    args: &[&str],
) -> io::Result<std::collections::BTreeSet<PathBuf>> {
    let bytes = git(root, args, &[directory])?;
    let paths = nul_paths(&bytes)?.into_iter().filter(|path| {
        path.parent() == Some(directory)
            && path.extension().is_some_and(|extension| extension == "sql")
    });
    paths
        .map(|path| {
            if path.to_str().is_none() {
                return Err(io::Error::other(format!(
                    "migration path is not valid UTF-8: {path:?}"
                )));
            }
            Ok(path)
        })
        .collect()
}

fn sqlx_version(path: &Path) -> Option<i64> {
    let (version, _) = path.file_name()?.to_str()?.split_once('_')?;
    version.parse().ok()
}

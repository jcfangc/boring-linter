use std::collections::{BTreeMap, BTreeSet};
use std::path::{Component, Path, PathBuf};
use std::{fs, io};

use crate::git_worktree::{Worktree, git, git_path, is_worktree_file, nul_paths};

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
            "--ita-invisible-in-index",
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
    if sqlx_order {
        let staged_files = new_staged_migration_files(&root, &directory, commit)?;
        let mut staged = BTreeMap::<_, Vec<_>>::new();
        let mut worktree = BTreeMap::<_, Vec<_>>::new();
        for path in current.difference(&applied) {
            let Some(version) = sqlx_version(path) else {
                continue;
            };
            if let Some(highest) = highest_version
                && version <= highest
            {
                findings.push(MigrationFinding {
                    path: path.clone(),
                    rule: "SQLX_MIGRATION_ORDER",
                    cause: format!("New migration version {version} must be greater than applied version {highest}."),
                });
            }
            let down = path
                .file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.ends_with(".down.sql"));
            let key = (version, down);
            // Intent-to-add entries do not exist in the staged diff, and a file
            // present in only one view must not collide across views.
            if staged_files.contains(path) {
                staged.entry(key).or_default().push(path);
            }
            // SQLx follows migration file symlinks, but ignores directories.
            match fs::metadata(root.join(path)) {
                Ok(metadata) if metadata.is_file() => {
                    worktree.entry(key).or_default().push(path);
                }
                Ok(_) => {}
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(error) => return Err(io::Error::other(format!("{path:?}: {error}"))),
            }
        }
        let duplicates: BTreeSet<_> = staged
            .into_iter()
            .chain(worktree)
            .filter(|(_, paths)| paths.len() > 1)
            .collect();
        for ((version, down), paths) in duplicates {
            let direction = if down { "rollback" } else { "forward" };
            findings.push(MigrationFinding {
                path: paths[0].clone(),
                rule: "SQLX_MIGRATION_VERSION_COLLISION",
                cause: format!(
                    "New SQLx version {version} has {} {direction} files, including {:?} and {:?}.",
                    paths.len(),
                    paths[0],
                    paths[1],
                ),
            });
        }
    }
    findings.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(findings)
}

fn new_staged_migration_files(
    root: &Path,
    directory: &Path,
    commit: &str,
) -> io::Result<BTreeSet<PathBuf>> {
    let bytes = git(
        root,
        &[
            "diff",
            "--cached",
            "--ita-invisible-in-index",
            "--no-ext-diff",
            "--no-renames",
            "--raw",
            "--diff-filter=A",
            "-z",
            commit,
        ],
        &[directory],
    )?;
    let mut fields = bytes.split(|&byte| byte == 0);
    let mut files = BTreeSet::new();
    while let Some(metadata) = fields.next().filter(|field| !field.is_empty()) {
        let path = fields
            .next()
            .ok_or_else(|| io::Error::other("Git staged migration entry is missing a path."))?;
        let mode = metadata.split(|&byte| byte == b' ').nth(1);
        if matches!(mode, Some(b"100644" | b"100755")) {
            files.insert(git_path(path)?);
        }
    }
    Ok(files)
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

fn scoped_paths(root: &Path, directory: &Path, args: &[&str]) -> io::Result<BTreeSet<PathBuf>> {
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

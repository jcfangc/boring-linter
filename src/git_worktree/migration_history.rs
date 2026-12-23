//! Compare frozen migration files against a local Git commit.

use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};

use super::{git, git_command, git_path, is_sql, is_worktree_file};
use crate::{Diagnostic, Severity};

#[derive(Default)]
pub struct MigrationHistoryReview {
    pub applicable: bool,
    baseline: Option<String>,
    findings: Vec<MigrationHistoryFinding>,
}

struct MigrationHistoryFinding {
    path: PathBuf,
    cause: String,
}

type Entries = BTreeMap<PathBuf, String>;

fn valid_object_id(id: &str) -> bool {
    matches!(id.len(), 40 | 64) && id.bytes().all(|byte| byte.is_ascii_hexdigit())
}

// Use a commit object, rather than a moving symbolic reference, for this check.
fn resolve_commit(directory: &Path, reference: &str) -> io::Result<Option<String>> {
    let revision = format!("{reference}^{{commit}}");
    let output = git_command(directory)
        .args([
            "rev-parse",
            "--verify",
            "--quiet",
            "--end-of-options",
            &revision,
        ])
        .output()?;
    if output.status.code() == Some(1) && output.stderr.is_empty() && output.stdout.is_empty() {
        return Ok(None);
    }
    if !output.status.success() || !output.stderr.is_empty() {
        return Err(io::Error::other(format!(
            "Could not resolve migration baseline {reference:?}: {}",
            String::from_utf8_lossy(&output.stderr).trim_end()
        )));
    }
    let id = str::from_utf8(&output.stdout)
        .map_err(io::Error::other)?
        .trim();
    if !valid_object_id(id) {
        return Err(io::Error::other(
            "Git returned an invalid migration baseline commit.",
        ));
    }
    Ok(Some(id.to_owned()))
}

fn baseline(directory: &Path, reference: Option<&str>) -> io::Result<Option<String>> {
    if let Some(reference) = reference {
        let commit = resolve_commit(directory, reference)?.ok_or_else(|| {
            io::Error::other(format!(
                "Migration baseline {reference:?} is not a local Git commit."
            ))
        })?;
        return Ok(Some(commit));
    }
    if let Some(commit) = resolve_commit(directory, "refs/remotes/origin/main")? {
        return Ok(Some(commit));
    }
    resolve_commit(directory, "refs/heads/main")
}

fn tree_entries(directory: &Path, commit: &str) -> io::Result<Entries> {
    regular_entries(
        &git(
            directory,
            &["ls-tree", "-r", "--full-tree", "-z", commit],
            &[],
        )?,
        false,
    )
}

// Tree records contain mode, object type and blob ID. Index records contain
// mode, blob ID and stage. Retain only regular files from a resolved snapshot.
fn regular_entries(bytes: &[u8], staged: bool) -> io::Result<Entries> {
    let mut entries = Entries::new();
    for record in bytes
        .split(|byte| *byte == 0)
        .filter(|record| !record.is_empty())
    {
        let separator = record
            .iter()
            .position(|byte| *byte == b'\t')
            .ok_or_else(|| io::Error::other("Git entry has no path."))?;
        let (metadata, name) = record.split_at(separator);
        let metadata = str::from_utf8(metadata).map_err(io::Error::other)?;
        let mut fields = metadata.split_ascii_whitespace();
        let (Some(mode), Some(second), Some(third), None) =
            (fields.next(), fields.next(), fields.next(), fields.next())
        else {
            return Err(io::Error::other("Malformed Git migration entry."));
        };
        if !matches!(mode, "100644" | "100755") {
            continue;
        }
        let id = if staged {
            if third != "0" {
                continue;
            }
            second
        } else {
            if second != "blob" {
                continue;
            }
            third
        };
        if !valid_object_id(id) {
            return Err(io::Error::other("Invalid migration blob ID."));
        }
        let path = git_path(&name[1..])?;
        if path.file_name().is_some_and(|name| name == "Cargo.toml")
            || migration_owner(&path).is_some()
        {
            entries.insert(path, id.to_owned());
        }
    }
    Ok(entries)
}

// A migration directory belongs to the repository root or a crate with its
// own manifest. Rust integration test fixture trees have their own lifecycle.
fn migration_owner(path: &Path) -> Option<&Path> {
    let directory = path.parent()?;
    if !is_sql(path)
        || directory
            .file_name()
            .is_none_or(|name| name != "migrations")
    {
        return None;
    }
    let owner = directory.parent()?;
    owner
        .components()
        .all(|component| component.as_os_str() != "tests")
        .then_some(owner)
}

fn migration_file(path: &Path, manifest_exists: impl FnOnce(&Path) -> bool) -> bool {
    migration_owner(path).is_some_and(|owner| {
        owner.as_os_str().is_empty() || manifest_exists(&owner.join("Cargo.toml"))
    })
}

fn has_worktree_migrations(root: &Path, paths: &[&Path]) -> io::Result<bool> {
    for path in paths {
        if let Some(owner) = migration_owner(path)
            && (owner.as_os_str().is_empty() || is_worktree_file(root, &owner.join("Cargo.toml"))?)
        {
            return Ok(true);
        }
    }
    Ok(false)
}

fn index_entries(directory: &Path, root: &Path) -> io::Result<Entries> {
    let mut entries = regular_entries(
        &git(
            directory,
            &["ls-files", "--stage", "--full-name", "-z"],
            &[root],
        )?,
        true,
    )?;
    if entries.is_empty() {
        return Ok(entries);
    }
    let empty = git(directory, &["hash-object", "--stdin"], &[])?;
    let empty = str::from_utf8(&empty).map_err(io::Error::other)?.trim();
    if !valid_object_id(empty) {
        return Err(io::Error::other("Git returned an invalid empty blob ID."));
    }
    let candidates: Vec<_> = entries
        .iter()
        .filter(|(_, id)| *id == empty)
        .map(|(path, _)| path.clone())
        .collect();
    for path in candidates {
        if super::staged::intent_to_add(directory, &root.join(&path))? {
            entries.remove(&path);
        }
    }
    Ok(entries)
}

impl MigrationHistoryReview {
    pub fn diagnostics(&self) -> impl Iterator<Item = Diagnostic<'_>> {
        self.findings.iter().map(|finding| Diagnostic {
            rule: "MIGRATION_HISTORY_IMMUTABILITY",
            path: &finding.path,
            line: 1,
            severity: Severity::Review,
            cause: finding.cause.clone(),
            remedy: crate::rule_requirements::requirements(80),
            exemption_reason: None,
        })
    }

    fn report(&mut self, path: &Path, cause: String) {
        self.findings.push(MigrationHistoryFinding {
            path: path.to_owned(),
            cause: match &self.baseline {
                Some(commit) => format!("{cause} Baseline {commit}."),
                None => cause,
            },
        });
    }
}

// Hash the actual working files without Git clean filters. This catches byte
// changes even when Git status considers their normalized content unchanged.
fn compare_worktree(
    directory: &Path,
    root: &Path,
    frozen: &Entries,
    index: &Entries,
    review: &mut MigrationHistoryReview,
) -> io::Result<()> {
    let mut batch = Vec::new();
    let mut bytes = 0;
    for (path, id) in frozen {
        if !index.contains_key(path) || !is_worktree_file(root, path)? {
            review.report(
                path,
                "Frozen migration is missing or is no longer a tracked regular file.".into(),
            );
            continue;
        }
        let full_path = root.join(path);
        let cost = full_path.as_os_str().as_encoded_bytes().len() + 16;
        if !batch.is_empty() && bytes + cost > 8 * 1024 {
            compare_batch(directory, &batch, review)?;
            batch.clear();
            bytes = 0;
        }
        batch.push((path.as_path(), id.as_str(), full_path));
        bytes += cost;
    }
    if !batch.is_empty() {
        compare_batch(directory, &batch, review)?;
    }
    Ok(())
}

fn compare_batch(
    directory: &Path,
    batch: &[(&Path, &str, PathBuf)],
    review: &mut MigrationHistoryReview,
) -> io::Result<()> {
    let paths: Vec<_> = batch.iter().map(|(_, _, path)| path.as_path()).collect();
    let output = git(directory, &["hash-object", "--no-filters"], &paths)?;
    let hashes: Vec<_> = str::from_utf8(&output)
        .map_err(io::Error::other)?
        .lines()
        .collect();
    if hashes.len() != batch.len() || hashes.iter().any(|id| !valid_object_id(id)) {
        return Err(io::Error::other(
            "Git returned invalid migration content hashes.",
        ));
    }
    for ((path, expected, _), actual) in batch.iter().zip(hashes) {
        if *expected != actual {
            review.report(
                path,
                "Frozen migration content differs from the baseline commit.".into(),
            );
        }
    }
    Ok(())
}

pub fn check_migration_history(
    root: &Path,
    current_paths: &[&Path],
    staged: bool,
    reference: Option<&str>,
    explicit: bool,
) -> io::Result<MigrationHistoryReview> {
    // Preserve the invocation directory for a relative GIT_INDEX_FILE.
    let directory = std::env::current_dir()?;
    let commit = baseline(&directory, reference)?;
    let tree = if let Some(commit) = &commit {
        tree_entries(&directory, commit)?
    } else {
        Entries::new()
    };
    let frozen: Entries = tree
        .iter()
        .filter(|(path, _)| migration_file(path, |manifest| tree.contains_key(manifest)))
        .map(|(path, id)| (path.clone(), id.clone()))
        .collect();

    // If no frozen file can have disappeared, the selected worktree evidence
    // suffices for applicability. Staged checks use the complete index.
    let index = if staged || !frozen.is_empty() {
        index_entries(&directory, root)?
    } else {
        Entries::new()
    };
    let current_migrations = if staged {
        index
            .keys()
            .any(|path| migration_file(path, |manifest| index.contains_key(manifest)))
    } else {
        has_worktree_migrations(root, current_paths)?
    };
    // Without a main baseline, HEAD is only evidence that migration history
    // exists. It cannot be used as a substitute freeze point for this branch.
    let head = if commit.is_none() {
        resolve_commit(&directory, "HEAD")?
    } else {
        None
    };
    let historical_migrations = if !current_migrations
        && !explicit
        && let Some(head) = &head
    {
        let entries = tree_entries(&directory, head)?;
        entries
            .keys()
            .any(|path| migration_file(path, |manifest| entries.contains_key(manifest)))
    } else {
        false
    };
    let mut review = MigrationHistoryReview {
        applicable: explicit || current_migrations || historical_migrations || !frozen.is_empty(),
        baseline: commit.clone(),
        findings: Vec::new(),
    };
    if !review.applicable {
        return Ok(review);
    }
    if commit.is_none() {
        // An entirely new repository has no history to freeze yet. Otherwise
        // ask the caller to identify its main branch or PR base.
        let has_history = head.is_some()
            || !git(&directory, &["rev-list", "--all", "--max-count=1"], &[])?.is_empty();
        if has_history {
            review.report(Path::new("."), "Cannot establish the migration baseline. Specify --migration-base with a local main or PR base commit.".into());
        }
        return Ok(review);
    }
    if staged {
        for (path, expected) in &frozen {
            match index.get(path) {
                Some(actual) if actual == expected => {}
                Some(_) => review.report(
                    path,
                    "Frozen migration content differs from the baseline commit.".into(),
                ),
                None => review.report(
                    path,
                    "Frozen migration is missing or lacks a regular resolved index entry.".into(),
                ),
            }
        }
    } else {
        compare_worktree(&directory, root, &frozen, &index, &mut review)?;
    }
    review.findings.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(review)
}

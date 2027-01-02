//! theme: migration_history
//! Compare frozen migration files against a local Git commit.

// boring:reason[110] The frozen tree and selected snapshot must use the same Git object reader and baseline identity across the comparison.
use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};

use super::{git, git_command, git_path, is_sql, is_worktree_file};
use crate::{Diagnostic, Severity};

const NO_REPLACEMENTS: &str = "--no-replace-objects";
const VERIFY: &[&str] = &[
    NO_REPLACEMENTS,
    "rev-parse",
    "--verify",
    "--quiet",
    "--end-of-options",
];
const LIST_TREE: &str = "ls-tree";
const RECURSIVE: &str = "-r";
const FULL_TREE: &str = "--full-tree";
const TERMINATED: &str = "-z";
const PARTS: usize = 2;
const INDEX: &[&str] = &["ls-files", "--stage", "--full-name", "-z"];
const EMPTY_HASH: &[&str] = &["hash-object", "--stdin"];
const RAW_HASH: &[&str] = &["hash-object", "--no-filters"];
const ANY_HISTORY: &[&str] = &[NO_REPLACEMENTS, "rev-list", "--all", "--max-count=1"];
const REMOTE_MAIN: &str = "refs/remotes/origin/main";
const LOCAL_MAIN: &str = "refs/heads/main";
const HEAD: &str = "HEAD";
const MANIFEST: &str = "Cargo.toml";
const MIGRATIONS: &str = "migrations";
const TESTS: &str = "tests";
const ROOT: &str = ".";
const RULE: &str = "MIGRATION_HISTORY_IMMUTABILITY";
const NUMBER: u16 = 80;
const FILE_START: usize = 1;
const NOT_FOUND: i32 = 1;
const SHA1_WIDTH: usize = 40;
const SHA256_WIDTH: usize = 64;
const INVALID_BASE: &str = "Git returned an invalid migration baseline commit.";
const INVALID_EMPTY: &str = "Git returned an invalid empty blob ID.";
const INVALID_HASHES: &str = "Git returned invalid migration content hashes.";
const UNRESOLVED: &str = "Cannot establish the migration baseline. Specify --migration-base with a local main or PR base commit.";
const WORKTREE_MISSING: &str =
    "Frozen migration is missing or is no longer a tracked regular file.";
const INDEX_MISSING: &str = "Frozen migration is missing or lacks a regular resolved index entry.";
const CHANGED: &str = "Frozen migration content differs from the baseline commit.";

/// One immutable baseline applies to every finding in the review.
#[derive(Default)]
pub struct MigrationHistoryReview {
    pub applicable: bool,
    baseline: Option<String>,
    findings: Vec<MigrationHistoryFinding>,
}

/// Own paths even when the corresponding files have disappeared.
struct MigrationHistoryFinding {
    path: PathBuf,
    cause: String,
}

// boring:reason[24] Index migration blobs and manifests by path for ordered snapshot comparison.
type Entries = BTreeMap<PathBuf, String>;

fn valid_object_id(id: &str) -> bool {
    matches!(id.len(), SHA1_WIDTH | SHA256_WIDTH) && id.bytes().all(|byte| byte.is_ascii_hexdigit())
}

// Use a commit object, rather than a moving symbolic reference, for this check.
fn resolve_commit(directory: &Path, reference: &str) -> io::Result<Option<String>> {
    let revision = format!("{reference}^{{commit}}");
    let output = git_command(directory).args(VERIFY).arg(revision).output()?;
    // Quiet verification distinguishes an absent ref from an operational failure.
    if output.status.code() == Some(NOT_FOUND)
        && output.stderr.is_empty()
        && output.stdout.is_empty()
    {
        // Only an absent candidate permits fallback.
        return Ok(None);
    }
    // Warnings about ambiguous refs must not select a baseline.
    if !output.status.success() || !output.stderr.is_empty() {
        // Preserve Git’s explanation with the requested ref.
        return Err(io::Error::other(format!(
            "Could not resolve migration baseline {reference:?}: {}",
            String::from_utf8_lossy(&output.stderr).trim_end()
        )));
    }
    let id = str::from_utf8(&output.stdout)
        .map_err(io::Error::other)?
        .trim();
    // Reject abbreviated or malformed output before using it as a revision.
    if !valid_object_id(id) {
        // Fail closed on unexpected Git output.
        return Err(io::Error::other(INVALID_BASE));
    }
    Ok(Some(id.to_owned()))
}

// boring:reason[50] The optional borrowed ref is Copy and only selects a lookup strategy.
fn baseline(directory: &Path, reference: Option<&str>) -> io::Result<Option<String>> {
    // An explicit PR base is authoritative even when main is available.
    if let Some(reference) = reference {
        // Missing explicit refs must not silently select another branch.
        let commit = resolve_commit(directory, reference)?.ok_or_else(|| {
            // Include the exact input for shallow checkouts.
            io::Error::other(format!(
                "Migration baseline {reference:?} is not a local Git commit."
            ))
        })?;
        return Ok(Some(commit));
    }
    // Prefer the fetched upstream over a potentially divergent local branch.
    if let Some(commit) = resolve_commit(directory, REMOTE_MAIN)? {
        // Avoid a second lookup once the freeze point is known.
        return Ok(Some(commit));
    }
    resolve_commit(directory, LOCAL_MAIN)
}

fn tree_entries(directory: &Path, commit: &str) -> io::Result<Entries> {
    let mut tree = regular_entries(
        &git(
            directory,
            &[
                NO_REPLACEMENTS,
                LIST_TREE,
                RECURSIVE,
                FULL_TREE,
                TERMINATED,
                commit,
            ],
            &[],
        )?,
        false,
    )?;
    // Only a workspace member can override a test fixture exclusion in the baseline.
    let ambiguous = tree
        .keys()
        .filter_map(|file| migration_owner(file))
        .any(|owner| owner.iter().any(|name| name == TESTS));
    // Read the immutable tree manifest only when an ambiguous owner is present.
    if ambiguous {
        // Parse the exact workspace declaration whose migration files are frozen.
        let bytes = tree
            .get(Path::new(MANIFEST))
            .map(|id| git(directory, &[NO_REPLACEMENTS, READ_BLOB, BLOB, id], &[]))
            .transpose()?
            .unwrap_or_default();
        let workspace = str::from_utf8(&bytes)
            .ok()
            .and_then(|source| source.parse::<toml::Table>().ok());
        let section = workspace.as_ref().and_then(|toml| toml.get(WORKSPACE));
        tree.retain(|file, _| {
            // Fixture manifests themselves remain available for membership checks.
            let Some(owner) = migration_owner(file) else {
                // Manifest keys cannot be reported as migrations.
                return true;
            };
            let listed = |field: &str| {
                // Common workspace globs select one path component at a time.
                section
                    .and_then(|doc| doc.get(field))
                    .and_then(toml::Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(toml::Value::as_str)
                    .any(|member| {
                        // Normalize Cargo's leading dot before matching components.
                        let pattern = Path::new(member)
                            .strip_prefix(CURRENT_DIR)
                            .unwrap_or(Path::new(member));
                        pattern.iter().count() == owner.iter().count()
                            && pattern
                                .iter()
                                .zip(owner.iter())
                                .all(|pair| pair.0 == MEMBER_WILDCARD || pair.0 == pair.1)
                    })
            };
            !owner.iter().any(|part| part == TESTS) || listed(MEMBERS) && !listed(EXCLUSIONS)
        });
    }
    Ok(tree)
    // boring:reason[51] Frozen manifest evidence must filter the complete tree before returning it.
}

const CURRENT_DIR: &str = ".";
const MEMBER_WILDCARD: &str = "*";
const EXCLUSIONS: &str = "exclude";
const WORKSPACE: &str = "workspace";
const MEMBERS: &str = "members";
const READ_BLOB: &str = "cat-file";
const NUL: u8 = 0;
const TAB: u8 = b'\t';
const REGULAR: &str = "100644";
const EXECUTABLE: &str = "100755";
const RESOLVED: &str = "0";
const BLOB: &str = "blob";
const MALFORMED: &str = "Malformed Git migration entry.";
const BAD_BLOB: &str = "Invalid migration blob ID.";

fn regular_entries(bytes: &[u8], staged: bool) -> io::Result<Entries> {
    // Git -z terminates every record. A truncated final name could hide a migration.
    if !bytes.is_empty() && bytes.last() != Some(&NUL) {
        // Do not infer a complete snapshot from partial output.
        return Err(io::Error::other(MALFORMED));
    }
    bytes
        .split(|byte| *byte == NUL)
        .filter(|record| !record.is_empty())
        .try_fold(Entries::new(), |mut entries, record| {
            // Split only the first tab because Git filenames can contain tabs.
            let mut parts = record.splitn(PARTS, |byte| *byte == TAB);
            let meta = parts.next().ok_or_else(|| io::Error::other(MALFORMED))?;
            let name = parts
                .next()
                .filter(|name| !name.is_empty())
                .ok_or_else(|| io::Error::other(MALFORMED))?;
            let Some(id) = regular_blob(meta, staged)? else {
                // Symlinks, gitlinks and conflict stages cannot satisfy a frozen file.
                return Ok(entries);
            };
            let path = git_path(name)?;
            // Keep crate ownership evidence alongside migration files only.
            if path.file_name().is_some_and(|name| name == MANIFEST)
                || migration_owner(&path).is_some()
            {
                // Own the object identity after the Git output buffer is dropped.
                entries.insert(path, id.to_owned());
            }
            Ok(entries)
            // boring:reason[51] Each record can extend the index only after both metadata and path are validated.
        })
}

fn regular_blob(meta: &[u8], staged: bool) -> io::Result<Option<&str>> {
    let meta = str::from_utf8(meta).map_err(io::Error::other)?;
    let mut fields = meta.split_ascii_whitespace();
    let mode = fields.next().ok_or_else(|| io::Error::other(MALFORMED))?;
    let second = fields.next().ok_or_else(|| io::Error::other(MALFORMED))?;
    let third = fields.next().ok_or_else(|| io::Error::other(MALFORMED))?;
    // The two Git formats both contain exactly three metadata fields.
    if fields.next().is_some() {
        // Reject unrecognized output rather than guessing which field is the hash.
        return Err(io::Error::other(MALFORMED));
    }
    // Only regular files have a comparable worktree representation.
    if !matches!(mode, REGULAR | EXECUTABLE) {
        // A symlink blob contains the link target, not SQL.
        return Ok(None);
    }
    // Index records end with a stage number while tree records end with a blob ID.
    let candidate = if staged {
        // Unmerged entries have no resolved stage zero.
        (third == RESOLVED).then_some(second)
    } else {
        // A tree or submodule cannot supply migration bytes.
        (second == BLOB).then_some(third)
    };
    // Validate only the object IDs that will participate in comparisons.
    if candidate.is_some_and(|id| !valid_object_id(id)) {
        // Never compare a truncated object ID.
        return Err(io::Error::other(BAD_BLOB));
    }
    Ok(candidate)
    // boring:reason[51] The metadata iterator must reach exhaustion to reject extra fields after the stage or ID.
}

// A migration directory belongs to the repository root or a crate with its
// own manifest. Rust integration test fixture trees have their own lifecycle.
fn migration_owner(path: &Path) -> Option<&Path> {
    let directory = path.parent()?;
    // Only direct SQL children of migrations are frozen.
    if !is_sql(path) || directory.file_name().is_none_or(|name| name != MIGRATIONS) {
        // Do not interpret documentation or nested support scripts as migrations.
        return None;
    }
    directory.parent()
}

// boring:reason[50] Consume a one-shot manifest lookup only for non-root crates.
fn migration_file(path: &Path, manifest_exists: impl FnOnce(&Path) -> bool) -> bool {
    migration_owner(path)
        .is_some_and(|owner| owner.as_os_str().is_empty() || manifest_exists(&owner.join(MANIFEST)))
}

fn has_worktree_migrations(root: &Path, paths: &[&Path]) -> io::Result<bool> {
    // Stop after the first owner with a manifest to avoid extra filesystem probes.
    paths
        .iter()
        .filter_map(|path| migration_owner(path))
        .map(|owner| {
            // Root migrations are valid even without a Cargo workspace.
            Ok(owner.as_os_str().is_empty() || is_worktree_file(root, &owner.join(MANIFEST))?)
        })
        .find(|result| !matches!(result, Ok(false)))
        .unwrap_or(Ok(false))
}

fn index_entries(directory: &Path, root: &Path) -> io::Result<Entries> {
    let mut entries = regular_entries(&git(directory, INDEX, &[root])?, true)?;
    // Avoid another Git invocation for snapshots without migration inputs.
    if entries.is_empty() {
        // There can be no intent-to-add placeholders in an empty snapshot.
        return Ok(entries);
    }
    let empty = git(directory, EMPTY_HASH, &[])?;
    let empty = str::from_utf8(&empty).map_err(io::Error::other)?.trim();
    // The repository selects the object format for the empty blob.
    if !valid_object_id(empty) {
        // Reject unexpected output before classifying placeholders.
        return Err(io::Error::other(INVALID_EMPTY));
    }
    // Only empty blobs need disambiguation. Clear confirmed placeholders in place.
    entries
        .iter_mut()
        .filter(|entry| entry.1 == empty)
        .try_for_each(|entry| {
            // A real empty file remains part of the snapshot.
            if super::staged::intent_to_add(directory, &root.join(entry.0))? {
                // No valid Git object ID can be an empty string.
                entry.1.clear();
            }
            Ok::<_, io::Error>(())
        })?;
    entries.retain(|_, id| !id.is_empty());
    Ok(entries)
    // boring:reason[51] The parsed map must stay mutable through placeholder removal after all fallible Git lookups.
}

impl MigrationHistoryReview {
    pub fn diagnostics(&self) -> impl Iterator<Item = Diagnostic<'_>> {
        self.findings.iter().map(|finding| Diagnostic {
            rule: RULE,
            path: &finding.path,
            line: FILE_START,
            severity: Severity::Review,
            cause: finding.cause.clone(),
            remedy: crate::rule_requirements::requirements(NUMBER),
            exemption_reason: None,
        })
    }

    fn report(&mut self, path: &Path, cause: &str) {
        let cause = self.baseline.as_ref().map_or_else(
            || cause.to_owned(),
            |commit| format!("{cause} Baseline {commit}."),
        );
        self.findings.push(MigrationHistoryFinding {
            path: path.to_owned(),
            cause,
        });
    }
}

/// Borrow the selected migration identities directly from the pinned tree.
struct Frozen<'a> {
    path: &'a Path,
    expected: &'a str,
}

/// Keep each absolute command argument paired with its repository-relative diagnostic.
struct HashRequest<'a> {
    migration: &'a Frozen<'a>,
    full_path: PathBuf,
}

const ARG_OVERHEAD: usize = 16;
const BATCH_BYTES: usize = 8 * 1024;
const EMPTY_BYTES: usize = 0;

fn compare_worktree(
    directory: &Path,
    root: &Path,
    frozen: &[Frozen<'_>],
    index: &Entries,
    review: &mut MigrationHistoryReview,
) -> io::Result<()> {
    // boring:reason[24] Git hashes one bounded argument batch per process. Reuse its capacity between calls.
    let mut batch = Vec::new();
    let mut bytes = EMPTY_BYTES;
    frozen.iter().try_for_each(|migration| {
        // A matching untracked copy cannot replace a deleted index entry.
        if !index.contains_key(migration.path) || !is_worktree_file(root, migration.path)? {
            // Removed paths cannot be passed to hash-object.
            review.report(migration.path, WORKTREE_MISSING);
            return Ok::<_, io::Error>(());
        }
        let full_path = root.join(migration.path);
        let cost = full_path.as_os_str().as_encoded_bytes().len() + ARG_OVERHEAD;
        // Flush before exceeding the budget, allowing a single long argument.
        if !batch.is_empty() && bytes + cost > BATCH_BYTES {
            // Reset both the buffer and its cost only after successful comparison.
            compare_batch(directory, &batch, review)?;
            batch.clear();
            bytes = EMPTY_BYTES;
        }
        batch.push(HashRequest {
            migration,
            full_path,
        });
        bytes += cost;
        Ok(())
    })?;
    // Avoid starting Git for an empty final batch.
    if !batch.is_empty() {
        // Compare the trailing requests that did not trigger a flush.
        compare_batch(directory, &batch, review)?;
    }
    Ok(())
    // boring:reason[51] Pending paths and their byte budget persist across iterations until the residual batch is flushed.
}

fn compare_batch(
    directory: &Path,
    batch: &[HashRequest<'_>],
    review: &mut MigrationHistoryReview,
) -> io::Result<()> {
    // boring:reason[24] Git accepts the bounded paths as one argument slice in the same order as its output.
    let paths: Vec<_> = batch
        .iter()
        .map(|request| request.full_path.as_path())
        .collect();
    let output = git(directory, RAW_HASH, &paths)?;
    let hashes = str::from_utf8(&output).map_err(io::Error::other)?.lines();
    // Verify cardinality before zip can silently truncate an incomplete response.
    if hashes.clone().count() != batch.len() || !hashes.clone().all(valid_object_id) {
        // A malformed response cannot identify which migration changed.
        return Err(io::Error::other(INVALID_HASHES));
    }
    batch
        .iter()
        .map(|request| request.migration)
        .zip(hashes)
        .filter_map(|entry| {
            // Keep only mismatches with their original diagnostic paths.
            let migration = entry.0;
            (migration.expected != entry.1).then_some(migration.path)
        })
        .for_each(|path| review.report(path, CHANGED));
    Ok(())
}

pub fn check_migration_history(
    root: &Path,
    current_paths: &[&Path],
    staged: bool,
    // boring:reason[50] Option<&str> copies a borrowed baseline selector without copying the revision text.
    reference: Option<&str>,
    explicit: bool,
    skip: &[PathBuf],
) -> io::Result<MigrationHistoryReview> {
    // Preserve the invocation directory for a relative GIT_INDEX_FILE.
    let directory = std::env::current_dir()?;
    let commit = baseline(&directory, reference)?;
    let tree = commit
        .as_deref()
        .map(|id| tree_entries(&directory, id))
        .transpose()?
        .unwrap_or_default();
    let included = |path: &Path| !skip.iter().any(|dir| path.starts_with(dir) && path != dir);
    let selected = |path: &Path, snapshot: &Entries| {
        // A nested migration belongs to the crate that existed in that exact snapshot.
        included(path) && migration_file(path, |manifest| snapshot.contains_key(manifest))
    };
    // boring:reason[24] Retain only borrowed migration pairs for applicability and ordered comparison without cloning the tree.
    let frozen: Vec<_> = tree
        .iter()
        .filter(|entry| selected(entry.0, &tree))
        .map(|entry| Frozen {
            path: entry.0,
            expected: entry.1,
        })
        .collect();
    let index = (staged || !frozen.is_empty())
        .then(|| index_entries(&directory, root))
        .transpose()?
        .unwrap_or_default();
    // Staged checks must ignore unstaged manifests and untracked migrations.
    let current = if staged {
        // Resolve owners against the complete index, including unchanged files.
        index.keys().any(|path| selected(path, &index))
    } else {
        // Worktree discovery has already applied directory exclusions.
        has_worktree_migrations(root, current_paths)?
    };
    // HEAD signals prior history but never substitutes for a missing main branch.
    let head = commit
        .is_none()
        .then(|| resolve_commit(&directory, HEAD))
        .transpose()?
        .flatten();
    let historical = head
        .as_deref()
        .filter(|_| !current && !explicit)
        .map(|id| tree_entries(&directory, id))
        .transpose()?
        .is_some_and(|entries| entries.keys().any(|path| selected(path, &entries)));
    let mut review = MigrationHistoryReview {
        applicable: explicit || current || historical || !frozen.is_empty(),
        baseline: commit,
        // boring:reason[24] Buffer at most one finding per frozen path for deterministic order across hash batches.
        findings: Vec::new(),
    };
    // Skip the remaining Git work for projects without migrations.
    if !review.applicable {
        // No historical or current migration evidence needs a freeze point.
        return Ok(review);
    }
    // Only a repository without any history may start without a freeze point.
    if review.baseline.is_none() {
        // Detached or unborn HEAD may still coexist with committed refs.
        if head.is_some() || !git(&directory, ANY_HISTORY, &[])?.is_empty() {
            // A missing main ref requires an explicit local base.
            review.report(Path::new(ROOT), UNRESOLVED);
        }
        return Ok(review);
    }
    // Select a single content source for the entire review.
    if staged {
        // Compare resolved blob IDs without opening any working files.
        frozen.iter().for_each(|migration| {
            // Distinguish missing paths from edits at the original path.
            let actual = index.get(migration.path);
            // An absent stage-zero entry cannot be compared by hash.
            if actual.is_none() {
                // Deletion and unresolved entries both lack a usable stage-zero blob.
                review.report(migration.path, INDEX_MISSING);
            } else if actual.is_some_and(|id| id != migration.expected) {
                // The index object differs even if the worktree was restored.
                review.report(migration.path, CHANGED);
            }
        });
    } else {
        // Read raw bytes without applying Git clean filters.
        compare_worktree(&directory, root, &frozen, &index, &mut review)?;
    }
    review.findings.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(review)
    // boring:reason[51] The chosen comparison fills the review before final ordering merges deletions with content changes.
}

#[cfg(test)]
mod tests_for_diagnostics;

#[cfg(test)]
mod tests_for_has_worktree_migrations;

#[cfg(test)]
mod tests_for_migration_file;

#[cfg(test)]
mod tests_for_migration_owner;

#[cfg(test)]
mod tests_for_regular_blob;

#[cfg(test)]
mod tests_for_regular_entries;

#[cfg(test)]
mod tests_for_report;

#[cfg(test)]
mod tests_for_valid_object_id;

#[cfg(test)]
mod test_support_for_check_migration_history;

#[cfg(test)]
mod tests_for_resolve_commit;

#[cfg(test)]
mod tests_for_baseline;

#[cfg(test)]
mod tests_for_tree_entries;

#[cfg(test)]
mod tests_for_index_entries;

#[cfg(test)]
mod tests_for_compare_batch;

#[cfg(test)]
mod tests_for_compare_worktree;

#[cfg(test)]
mod tests_for_check_migration_history;

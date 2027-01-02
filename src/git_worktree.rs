//! theme: git_worktree
//! Enumerate Git-visible regular files without following links or expanding user pathspecs.
use std::collections::BTreeSet;
use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

const GIT: &str = "git";
const TRACE: &[u8] = b"GIT_TRACE";
const MODES: [&str; 4] = [
    "GIT_LITERAL_PATHSPECS",
    "GIT_GLOB_PATHSPECS",
    "GIT_NOGLOB_PATHSPECS",
    "GIT_ICASE_PATHSPECS",
];
const LITERAL: &str = "--literal-pathspecs";
const END_OPTIONS: &str = "--";
const INCLUDE: &str = ":(top,literal)";
const EXCLUDE: &str = ":(top,literal,exclude)";
const DIRECTORY: &str = "/";
const TRACKED: &[&str] = &["ls-files", "--cached", "--stage", "-z"];
const AFTER_TAB: usize = 1;
const FIELD_TAB: u8 = b'\t';
const NORMAL_STAGE: &str = "0";
const PLAIN_MODE: &str = "100644";
const EXEC_MODE: &str = "100755";
const BAD_STAGE: &str = "Invalid Git index record";
const EMPTY_SHA1: &str = "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391";
const EMPTY_SHA256: &str = "473a0f4c3be8a93681a267e3b1e9a7dcda1185436fe141f7749120a303721813";
const VISIBLE: &[&str] = &[
    "ls-files",
    "--cached",
    "--others",
    "--exclude-standard",
    "-z",
];
const ROOT: &[&str] = &["rev-parse", "--show-toplevel"];
const ADMIN: &[&str] = &["rev-parse", "--absolute-git-dir"];
const NO_ANCHOR: &str = "absolute source selector has no filesystem root";
const NUL: u8 = 0;
const LF: &[u8] = b"\n";
const RUST: &str = "rs";
const PYTHON: &str = "py";
const SQL: &str = "sql";
const ARG_OVERHEAD: usize = INCLUDE.len() + size_of::<usize>() + 1;
const ARG_LIMIT: usize = 8 * 1024;
const EMPTY: usize = 0;

/// Keep the root alongside its ordered, repository-relative source paths.
pub struct Worktree {
    pub root: PathBuf,
    pub sources: BTreeSet<PathBuf>,
}

fn git_command(dir: &Path) -> Command {
    let mut command = Command::new(GIT);
    command.current_dir(dir);
    // Literal and exclusion pathspecs both conflict with inherited global modes.
    for mode in MODES {
        // Preserve alternate index and worktree variables used by Git hooks.
        command.env_remove(mode);
    }
    // Git tracing writes to stderr, which also carries partial traversal warnings.
    for key in std::env::vars_os()
        .map(|entry| entry.0)
        .filter(|key| key.as_encoded_bytes().starts_with(TRACE))
    {
        // Only suppress trace variables in this child.
        command.env_remove(key);
    }
    command
    // boring:reason[51] Return the command only after both environment filters are applied.
}

pub(crate) fn git(dir: &Path, args: &[&str], paths: &[&Path]) -> io::Result<Vec<u8>> {
    scan_git(dir, args, paths, &[])
}

// Git applies exclusions before walking untracked directories. Prefix each user
// path with literal magic so a directory named "[old]" cannot hide its siblings.
fn scan_git(dir: &Path, args: &[&str], paths: &[&Path], skip: &[PathBuf]) -> io::Result<Vec<u8>> {
    let mut command = git_command(dir);
    // Without exclusions every user argument can use Git's global literal mode.
    if skip.is_empty() {
        // Keep options ahead of any paths beginning with a dash.
        command.arg(LITERAL).args(args);
        // Commands without paths do not all accept a trailing separator.
        if !paths.is_empty() {
            // Protect dash-prefixed selectors.
            command.arg(END_OPTIONS).args(paths);
        }
    } else {
        // With exclusions each argument needs explicit root-relative magic.
        command.args(args).arg(END_OPTIONS);
        command.args(paths.iter().map(|path| {
            // Preserve native path bytes, including spaces and metacharacters.
            let mut spec = OsString::from(INCLUDE);
            spec.push(path);
            spec
            // boring:reason[51] The literal prefix and path form one owned argv entry.
        }));
        command.args(skip.iter().map(|path| {
            // Never substitute a replacement character for a non-UTF-8 directory.
            let mut spec = OsString::from(EXCLUDE);
            spec.push(path);
            spec.push(DIRECTORY);
            spec
            // boring:reason[51] The trailing separator confines the assembled exclusion to descendants.
        }));
    }
    let output = command.output()?;
    // Git can report an incomplete directory walk with a successful status.
    if !output.status.success() || !output.stderr.is_empty() {
        // Do not expose partial stdout as a complete file list.
        return Err(io::Error::other(format!(
            "git {} failed: {}",
            args.first().copied().unwrap_or_default(),
            String::from_utf8_lossy(&output.stderr).trim_end()
        )));
    }
    Ok(output.stdout)
    // boring:reason[51] Git must run with the assembled options and path arguments before status validation.
}

/// Decode one Git path without trimming whitespace or replacing invalid bytes.
pub(crate) fn git_path(bytes: &[u8]) -> io::Result<PathBuf> {
    // Unix OsStr accepts the original byte sequence.
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        // Copy directly from the borrowed Git record into the result path.
        Ok(PathBuf::from(std::ffi::OsStr::from_bytes(bytes)))
    }
    // Refuse lossy conversion where arbitrary bytes cannot represent a native path.
    #[cfg(not(unix))]
    {
        // Decode the complete record before constructing a platform path.
        Ok(PathBuf::from(
            str::from_utf8(bytes).map_err(io::Error::other)?,
        ))
    }
}

/// List tracked files that still exist as regular files in the worktree.
pub fn tracked_regular_files(root: &Path) -> io::Result<BTreeSet<PathBuf>> {
    tracked_outside(root, &[])
}

pub fn tracked_outside(root: &Path, skip: &[PathBuf]) -> io::Result<BTreeSet<PathBuf>> {
    tracked_selection(root, &[], skip)
}

/// Limit Git's index query before checking filesystem metadata for each matching file.
/// Both the selection and exclusions are literal repository-relative paths.
pub fn tracked_selection(
    root: &Path,
    paths: &[&Path],
    skip: &[PathBuf],
) -> io::Result<BTreeSet<PathBuf>> {
    let entries = scan_git(root, TRACKED, paths, skip)?;
    // boring:reason[24] The public result deduplicates index stages and sorts the surviving tracked paths.
    entries
        .split(|byte| *byte == NUL)
        .filter(|entry| !entry.is_empty())
        .filter_map(|entry| {
            // Propagate path decoding and filesystem errors instead of dropping them.
            (|| -> io::Result<Option<PathBuf>> {
                // A literal tab can occur in the name after the stage header.
                let offset = entry
                    .iter()
                    .position(|byte| *byte == FIELD_TAB)
                    .ok_or_else(|| io::Error::other(BAD_STAGE))?;
                let mut fields = str::from_utf8(&entry[..offset])
                    .map_err(io::Error::other)?
                    .split_ascii_whitespace();
                let mode = fields.next();
                let id = fields.next().ok_or_else(|| io::Error::other(BAD_STAGE))?;
                let path = git_path(&entry[offset + AFTER_TAB..])?;
                // Only resolved regular blobs can supply versioned evidence.
                if !matches!(mode, Some(PLAIN_MODE | EXEC_MODE))
                    || fields.next() != Some(NORMAL_STAGE)
                {
                    // Reject conflicts, Git links and symlinks even when the worktree changed type.
                    return Ok(None);
                }
                // Only an empty object ID can represent an intent-to-add placeholder.
                if matches!(id, EMPTY_SHA1 | EMPTY_SHA256)
                    && staged::intent_to_add(root, &root.join(&path))?
                {
                    // A placeholder has no committed bytes yet.
                    return Ok(None);
                }
                Ok(is_worktree_file(root, &path)?.then_some(path))
                // boring:reason[51] The metadata cursor is consumed once before the optional path becomes a result.
            })()
            .transpose()
        })
        .collect()
}

pub fn is_source(path: &Path) -> bool {
    is_sql(path)
        || path
            .extension()
            .is_some_and(|suffix| suffix == RUST || suffix == PYTHON)
}

pub fn is_sql(path: &Path) -> bool {
    path.extension()
        .is_some_and(|suffix| suffix.eq_ignore_ascii_case(SQL))
}

pub(crate) fn is_worktree_file(root: &Path, relative: &Path) -> io::Result<bool> {
    let mut path = root.to_path_buf();
    let mut components = relative.components().peekable();
    // Look at ancestors first. A symlink or type change higher in the
    // tree must not turn a now-absent tracked file into an I/O error.
    while let Some(component) = components.next() {
        // Inspect each component without resolving a symlink.
        path.push(component);
        let final_component = components.peek().is_none();
        // boring:reason[25] A changed ancestor invalidates the remaining path.
        match fs::symlink_metadata(&path) {
            // A terminal directory or symlink cannot be scanned as a file.
            // Only the final component is allowed to be a regular file.
            Ok(metadata) if final_component => return Ok(metadata.is_file()),
            // Never traverse links, even when they point back inside the repository.
            // A file in an ancestor position also hides the old entry.
            Ok(metadata) if !metadata.is_dir() => return Ok(false),
            // Continue down a real directory.
            Ok(_) => {}
            // A removed file can still exist in the index.
            // Treat only missing components as absent.
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(false),
            // Fail closed when permissions prevent inspection.
            Err(error) => return Err(io::Error::other(format!("{relative:?}: {error}"))),
        }
    }
    Ok(false)
    // boring:reason[51] The path buffer and component cursor advance together until the leaf or first invalid ancestor.
}

impl Worktree {
    pub fn root() -> io::Result<PathBuf> {
        let location = git(&std::env::current_dir()?, ROOT, &[])?;
        let location = location.strip_suffix(LF).unwrap_or(&location);
        fs::canonicalize(git_path(location)?)
    }

    pub fn git_dir(root: &Path) -> io::Result<PathBuf> {
        let location = git(root, ADMIN, &[])?;
        fs::canonicalize(git_path(location.strip_suffix(LF).unwrap_or(&location))?)
    }

    // boring:reason[50] The optional borrowed selector slice is Copy.
    pub fn discover(selectors: Option<&[PathBuf]>) -> io::Result<Self> {
        Self::discover_at(Self::root()?, selectors)
    }

    // boring:reason[50] Transfer the owned root to the result while copying only the optional selector reference.
    pub fn discover_at(root: PathBuf, selectors: Option<&[PathBuf]>) -> io::Result<Self> {
        Self::discover_outside(root, selectors, &[])
    }

    pub fn discover_outside(
        // boring:reason[50] Move the root into Worktree without cloning its native path.
        root: PathBuf,
        // boring:reason[50] This optional slice reference is Copy and owns no selector data.
        selectors: Option<&[PathBuf]>,
        skip: &[PathBuf],
    ) -> io::Result<Self> {
        // boring:reason[24] Deduplicate tracked and untracked sources across argument batches.
        let mut sources = BTreeSet::new();
        // An empty explicit selection must never widen to a repository scan.
        if let Some(selectors) = selectors {
            // Normalize once so each batch stays sorted for exact membership checks.
            let paths = relative_selectors(&root, selectors)?;
            // boring:reason[24] Reuse a bounded argv buffer for large config selections.
            let mut batch = Vec::new();
            let mut bytes = EMPTY;
            // Limit each command even when selectors came from JSON rather than argv.
            for path in &paths {
                // Reserve space for the pathspec prefix, terminator and argv pointer.
                let cost = path.as_os_str().as_encoded_bytes().len() + ARG_OVERHEAD;
                // boring:reason[25] Flush before the next argument overflows the byte budget.
                if !batch.is_empty() && bytes + cost > ARG_LIMIT {
                    // Git failures invalidate all previous batches.
                    collect_sources(&root, &batch, &mut sources, skip)?;
                    batch.clear();
                    bytes = EMPTY;
                }
                batch.push(path.as_path());
                bytes += cost;
            }
            // Skip Git entirely if normalization removed every selector.
            if !batch.is_empty() {
                // Flush the final partial batch.
                collect_sources(&root, &batch, &mut sources, skip)?;
            }
            // boring:reason[51] The batch and byte count persist until the final flush.
        } else {
            // Only an absent selection means all visible sources.
            collect_sources(&root, &[], &mut sources, skip)?;
        }
        Ok(Self { root, sources })
        // boring:reason[51] Both selection modes populate the source set transferred into the result.
    }
}

fn collect_sources(
    root: &Path,
    paths: &[&Path],
    sources: &mut BTreeSet<PathBuf>,
    skip: &[PathBuf],
) -> io::Result<()> {
    let entries = scan_git(root, VISIBLE, paths, skip)?;
    // Git's NUL framing preserves embedded newlines and tabs in filenames.
    for entry in entries
        .split(|byte| *byte == NUL)
        .filter(|entry| !entry.is_empty())
    {
        // Decode before applying extension and exact path checks.
        let path = git_path(entry)?;
        // boring:reason[25] Git may expand a directory prefix or return a deleted tracked path.
        if is_source(&path)
            && (paths.is_empty() || paths.binary_search(&path.as_path()).is_ok())
            && is_worktree_file(root, &path)?
        {
            // An index entry can overlap an untracked path after a type change.
            sources.insert(path);
        }
    }
    Ok(())
}

fn relative_selectors(root: &Path, selectors: &[PathBuf]) -> io::Result<BTreeSet<PathBuf>> {
    // boring:reason[24] Sort and deduplicate normalized selectors before binary search in each batch.
    let mut selected = BTreeSet::new();
    let root = root.canonicalize()?;
    // Ignore unsupported extensions before doing filesystem work.
    for selector in selectors.iter().filter(|file| is_source(file)) {
        // Resolve user selectors from the invoking directory.
        let absolute = std::path::absolute(selector)?;
        let anchor = absolute
            .ancestors()
            .last()
            .ok_or_else(|| io::Error::other(NO_ANCHOR))?;
        let from_anchor = absolute.strip_prefix(anchor).map_err(io::Error::other)?;
        // boring:reason[25] Check the input components before canonicalize can substitute a symlink target.
        if !is_worktree_file(anchor, from_anchor)? {
            // A link in the original spelling cannot become a valid selector.
            continue;
        }
        // boring:reason[25] The file can change between metadata checks and resolution.
        let canonical = match fs::canonicalize(&absolute) {
            // Retain the canonical spelling for comparison with Git.
            Ok(path) => path,
            // A disappeared path no longer selects a source.
            Err(error)
                // A replaced ancestor can make its descendant unreachable.
                if matches!(
                    error.kind(),
                    io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
                ) =>
            {
                // Preserve the rest of the selection.
                continue;
            }
            // Other failures prevent a trustworthy selection.
            Err(error) => return Err(io::Error::other(format!("{selector:?}: {error}"))),
        };
        // boring:reason[25] Exclude paths that resolve outside the worktree.
        if let Ok(relative) = canonical.strip_prefix(&root)
            && is_source(relative)
        {
            // Git reports repository-relative names.
            selected.insert(relative.to_path_buf());
        }
    }
    Ok(selected)
    // boring:reason[51] Deduplication spans all selectors, including aliases in different batches.
}

mod staged;
pub use staged::{StagedFiles, StagedSource};

mod migration_history;
pub use migration_history::{MigrationHistoryReview, check_migration_history};

#[cfg(test)]
mod test_support_for_worktree;

#[cfg(test)]
mod tests_for_git_command;

#[cfg(test)]
mod tests_for_git;

#[cfg(test)]
mod tests_for_scan_git;

#[cfg(test)]
mod tests_for_git_path;

#[cfg(test)]
mod tests_for_tracked_regular_files;

#[cfg(test)]
mod tests_for_tracked_outside;

#[cfg(test)]
mod tests_for_is_source;

#[cfg(test)]
mod tests_for_is_sql;

#[cfg(test)]
mod tests_for_is_worktree_file;

#[cfg(test)]
mod tests_for_root;

#[cfg(test)]
mod tests_for_discover;

#[cfg(test)]
mod tests_for_git_dir;

#[cfg(test)]
mod tests_for_discover_at;

#[cfg(test)]
mod tests_for_discover_outside;

#[cfg(test)]
mod tests_for_collect_sources;

#[cfg(test)]
mod tests_for_relative_selectors;

#[cfg(test)]
mod tests_for_tracked_selection;

//! theme: staged
//! Resolve raw Git index records and read their original blobs from the invoking directory.

use std::collections::BTreeSet;
use std::io;
use std::path::{Component, Path, PathBuf};

use super::{git, git_path, is_source};

const NO_REPLACEMENTS: &str = "--no-replace-objects";
const READ_OBJECT: &str = "cat-file";
const BLOB: &str = "blob";
const DIFF: &str = "diff";
const CACHED: &str = "--cached";
const FULL_PATH: &str = "--no-relative";
const NO_RENAMES: &str = "--no-renames";
const VISIBLE: &str = "--ita-visible-in-index";
const INVISIBLE: &str = "--ita-invisible-in-index";
const TERMINATED: &str = "-z";
const RAW_DIFF: &[&str] = &[
    NO_REPLACEMENTS,
    DIFF,
    CACHED,
    "--raw",
    "--no-abbrev",
    FULL_PATH,
    NO_RENAMES,
    "--no-ext-diff",
    "--no-textconv",
    INVISIBLE,
    "--diff-filter=AMTU",
    TERMINATED,
];
const ENTRY: &[&str] = &["ls-files", "--stage", "--full-name", TERMINATED];
const ROOT: &[&str] = &["rev-parse", "--show-toplevel"];
const STATUS: &str = "--name-status";
const REGULAR: &str = "100644";
const EXECUTABLE: &str = "100755";
const RESOLVED: &str = "0";
const UNMERGED: &str = "U";
const NEW: &str = "A";
const MODIFIED: &str = "M";
const TYPE_CHANGE: &str = "T";
const SHA1: usize = 40;
const SHA256: usize = 64;
const ZERO_DIGIT: u8 = b'0';
const NUL: u8 = 0;
const END: &[u8] = b"\0";
const LF: &[u8] = b"\n";
const TAB: u8 = b'\t';
const PARTS: usize = 2;
const BAD_DIFF: &str = "Git returned a malformed staged diff entry";
const BAD_ENTRY: &str = "Expected a regular stage-0 index file";
const BAD_PATH: &str = "Expected the exact staged file path";
const BAD_ID: &str = "Invalid Git blob ID for staged file";
const BAD_ENCODING: &str = "staged source path is not valid UTF-8";

/// Keep relative alternate indices anchored to the caller’s original directory.
pub struct StagedFiles {
    working_directory: PathBuf,
    pub sources: Vec<StagedSource>,
}

/// A resolved path and immutable blob identity from the same raw diff.
pub struct StagedSource {
    pub path: PathBuf,
    blob: String,
}

impl StagedFiles {
    // boring:reason[50] Option<&[PathBuf]> is Copy and borrows the caller's selector list.
    // boring:reason[68] Keep the public entry point for callers without project-level exclusions.
    pub fn discover(selectors: Option<&[PathBuf]>) -> io::Result<Self> {
        Self::discover_outside(selectors, &[])
    }

    // boring:reason[50] The optional selector slice is Copy and is consumed by the normalization step.
    pub fn discover_outside(selectors: Option<&[PathBuf]>, skip: &[PathBuf]) -> io::Result<Self> {
        let working_directory = std::env::current_dir()?;
        let selected = selectors
            .map(|paths| staged_selectors(&working_directory, paths))
            .transpose()?;
        // Disabling rename detection presents the destination as an addition with its own path.
        let diff = super::scan_git(&working_directory, RAW_DIFF, &[], skip)?;
        let sources = parse_diff(&diff, selected.as_ref())?;
        Ok(Self {
            working_directory,
            sources,
        })
    }

    /// Configuration must be read before applying its directory exclusions to the diff.
    pub fn read_config(root: &Path, path: &Path) -> io::Result<Option<Vec<u8>>> {
        let reader = Self {
            working_directory: std::env::current_dir()?,
            sources: Default::default(),
        };
        reader.read_regular_file(root, path)
    }

    /// Read a single file even when unchanged relative to HEAD.
    pub fn read_regular_file(&self, root: &Path, path: &Path) -> io::Result<Option<Vec<u8>>> {
        let full = root.join(path);
        let entries = git(&self.working_directory, ENTRY, &[&full])?;
        // Only an absent index entry can default to no configuration.
        if entries.is_empty() {
            // Never fall back to a possibly newer worktree file.
            return Ok(None);
        }
        let blob = entry_blob(&entries, path)?;
        let contents = git(
            &self.working_directory,
            &[NO_REPLACEMENTS, READ_OBJECT, BLOB, blob],
            &[],
        )?;
        // A placeholder and a genuinely empty file share an object ID.
        if contents.is_empty() && intent_to_add(&self.working_directory, &full)? {
            // The placeholder has no staged bytes to validate yet.
            return Ok(None);
        }
        Ok(Some(contents))
    }

    pub fn read(&self, source: &StagedSource) -> io::Result<Vec<u8>> {
        // JSON diagnostics must identify the exact original path.
        if source.path.to_str().is_none() {
            // Lossy replacement could conflate two different exemption scopes.
            return Err(io::Error::other(BAD_ENCODING));
        }
        git(
            &self.working_directory,
            &[NO_REPLACEMENTS, READ_OBJECT, BLOB, &source.blob],
            &[],
        )
    }
}

fn verified_blob(blob: &str) -> io::Result<&str> {
    // Both Git object formats require full, nonzero hexadecimal IDs for a resolved blob.
    if !matches!(blob.len(), SHA1 | SHA256)
        || !blob.bytes().all(|byte| byte.is_ascii_hexdigit())
        || blob.bytes().all(|byte| byte == ZERO_DIGIT)
    {
        // An all-zero destination cannot be passed to cat-file.
        return Err(io::Error::other(BAD_ID));
    }
    Ok(blob)
}

fn entry_blob<'a>(entries: &'a [u8], path: &Path) -> io::Result<&'a str> {
    let entry = entries
        .strip_suffix(END)
        .filter(|bytes| !bytes.contains(&NUL))
        .ok_or_else(|| io::Error::other(BAD_ENTRY))?;
    let mut parts = entry.splitn(PARTS, |byte| *byte == TAB);
    let metadata = parts.next().ok_or_else(|| io::Error::other(BAD_ENTRY))?;
    let name = parts.next().ok_or_else(|| io::Error::other(BAD_PATH))?;
    // Git can return descendants when a requested file is really a directory.
    if git_path(name)? != path {
        // Do not interpret the first descendant as the requested lock.
        return Err(io::Error::other(BAD_PATH));
    }
    let mut fields = str::from_utf8(metadata)
        .map_err(io::Error::other)?
        .split_ascii_whitespace();
    // Require one resolved regular file. Conflicts and symbolic links are never policy inputs.
    let [Some(REGULAR | EXECUTABLE), Some(blob), Some(RESOLVED), None] =
        [fields.next(), fields.next(), fields.next(), fields.next()]
    else {
        // A single unresolved stage can remain after a modify/delete conflict.
        return Err(io::Error::other(BAD_ENTRY));
    };
    verified_blob(blob)
    // boring:reason[51] Consume the path and all metadata fields before accepting the borrowed blob ID.
}

fn parse_diff(
    diff: &[u8],
    // boring:reason[50] The optional selector index is a Copy reference shared by all records.
    selected: Option<&BTreeSet<PathBuf>>,
) -> io::Result<Vec<StagedSource>> {
    // Git returns no delimiter for an empty diff.
    if diff.is_empty() {
        // An empty index contributes no source files.
        return Ok(Default::default());
    }
    let records = diff
        .strip_suffix(END)
        .ok_or_else(|| io::Error::other(BAD_DIFF))?;
    let mut fields = records.split(|byte| *byte == NUL);
    // boring:reason[24] Store selected blobs for stable path ordering and later indexed reads.
    let mut sources = Vec::new();
    // Raw -z output interleaves metadata with paths that can contain whitespace.
    while let Some(metadata) = fields.next() {
        // Consume the matching path even when the caller excludes this particular record.
        let name = fields
            .next()
            .filter(|name| !name.is_empty())
            .ok_or_else(|| io::Error::other(BAD_DIFF))?;
        sources.extend(diff_source(metadata, git_path(name)?, selected)?);
    }
    sources.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(sources)
    // boring:reason[51] The cursor consumes pairs until exhaustion and each accepted path joins the final in-place sort.
}

fn diff_source(
    metadata: &[u8],
    // boring:reason[50] Move the decoded path directly into its selected source descriptor.
    path: PathBuf,
    // boring:reason[50] The optional selection reference is Copy.
    selected: Option<&BTreeSet<PathBuf>>,
) -> io::Result<Option<StagedSource>> {
    let mut fields = str::from_utf8(metadata)
        .map_err(io::Error::other)?
        .split_ascii_whitespace();
    // With renames disabled every raw record has one status and one path.
    let [Some(_), Some(mode), Some(_), Some(blob), Some(status), None] = [
        fields.next(),
        fields.next(),
        fields.next(),
        fields.next(),
        fields.next(),
        fields.next(),
    ] else {
        // Unexpected metadata cannot establish a source identity.
        return Err(io::Error::other(BAD_DIFF));
    };
    // Explicit selectors bound the check, including conflicts.
    if !is_source(&path) || selected.is_some_and(|paths| !paths.contains(&path)) {
        // Ignore unsupported languages and paths outside this invocation.
        return Ok(None);
    }
    // An unmerged entry has no single version that can be reviewed.
    if status == UNMERGED {
        // Report the affected path before considering the zero destination mode.
        return Err(io::Error::other(format!(
            "Unresolved staged source: {path:?}"
        )));
    }
    // Git was asked for additions, edits, type changes and conflicts only.
    if !matches!(status, NEW | MODIFIED | TYPE_CHANGE) {
        // Do not accept unexpected rename or deletion records.
        return Err(io::Error::other(BAD_DIFF));
    }
    // Ignore symlinks and submodule entries without following their targets.
    if !matches!(mode, REGULAR | EXECUTABLE) {
        // Only regular files can provide source bytes.
        return Ok(None);
    }
    Ok(Some(StagedSource {
        path,
        blob: verified_blob(blob)?.into(),
    }))
    // boring:reason[51] Check exhaustion after extracting the fifth column so a sixth cannot be misinterpreted.
}

pub(super) fn intent_to_add(directory: &Path, path: &Path) -> io::Result<bool> {
    let status = |visibility| {
        // Only intent-to-add entries disappear when Git hides placeholders.
        git(
            directory,
            &[
                NO_REPLACEMENTS,
                DIFF,
                CACHED,
                STATUS,
                FULL_PATH,
                NO_RENAMES,
                visibility,
                TERMINATED,
            ],
            &[path],
        )
    };
    Ok(status(VISIBLE)? != status(INVISIBLE)?)
}

fn staged_selectors(working_directory: &Path, paths: &[PathBuf]) -> io::Result<BTreeSet<PathBuf>> {
    let root = git(working_directory, ROOT, &[])?;
    let root = git_path(root.strip_suffix(LF).unwrap_or(&root))?.canonicalize()?;
    let working_directory = working_directory.canonicalize()?;
    // boring:reason[24] Deduplicate normalized selector paths for membership queries against every diff record.
    Ok(paths
        .iter()
        .filter(|path| is_source(path))
        .filter_map(|path| {
            // Resolve lexically because the index can still contain files missing from disk.
            let absolute = working_directory.join(path);
            let normalized = absolute
                .components()
                .fold(PathBuf::new(), |mut result, component| {
                    // Resolve parent segments before testing the repository boundary.
                    match component {
                        // The current directory never changes the accumulated path.
                        Component::CurDir => {}
                        // Skip one directory without traversing a working tree symlink.
                        Component::ParentDir => {
                            // Popping a filesystem root leaves it intact.
                            result.pop();
                        }
                        // Keep platform prefixes and ordinary path components.
                        _ => result.push(component),
                    }
                    result
                    // boring:reason[51] Each component updates the same accumulator before it moves to the next fold step.
                });
            normalized.strip_prefix(&root).ok().map(Path::to_owned)
        })
        .collect())
}

#[cfg(test)]
mod tests_for_verified_blob;

#[cfg(test)]
mod tests_for_entry_blob;

#[cfg(test)]
mod tests_for_parse_diff;

#[cfg(test)]
mod tests_for_diff_source;

#[cfg(test)]
mod test_support_for_staged_files;

#[cfg(test)]
mod tests_for_discover;

#[cfg(test)]
mod tests_for_discover_outside;

#[cfg(test)]
mod tests_for_read_config;

#[cfg(test)]
mod tests_for_read;

#[cfg(test)]
mod tests_for_read_regular_file;

#[cfg(test)]
mod tests_for_intent_to_add;

#[cfg(test)]
mod tests_for_staged_selectors;

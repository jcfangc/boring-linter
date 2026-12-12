use std::collections::BTreeSet;
use std::io;
use std::path::{Component, Path, PathBuf};

use super::{git, git_path, is_source};

pub struct StagedFiles {
    working_directory: PathBuf,
    pub sources: Vec<StagedSource>,
}

pub struct StagedSource {
    pub path: PathBuf,
    blob: String,
}

impl StagedFiles {
    pub fn discover(selectors: Option<&[PathBuf]>) -> io::Result<Self> {
        let working_directory = std::env::current_dir()?;
        let selected = selectors
            .map(|paths| staged_selectors(&working_directory, paths))
            .transpose()?;
        // Keep the original cwd so a relative GIT_INDEX_FILE retains its meaning.
        // --no-renames presents a rename as a deletion and an addition.
        let diff = git(
            &working_directory,
            &[
                "diff",
                "--cached",
                "--raw",
                "--no-abbrev",
                "--no-relative",
                "--no-renames",
                "--no-ext-diff",
                "--no-textconv",
                "--ita-invisible-in-index",
                "--diff-filter=AMT",
                "-z",
            ],
            &[],
        )?;
        let records = diff.strip_suffix(b"\0").unwrap_or(&diff);
        let mut fields = records
            .split(|&byte| byte == 0)
            .filter(|field| !field.is_empty());
        let mut sources = Vec::new();
        while let Some(metadata) = fields.next() {
            let path = fields
                .next()
                .ok_or_else(|| io::Error::other("Git staged diff entry has no path"))?;
            let metadata = str::from_utf8(metadata).map_err(io::Error::other)?;
            let mut columns = metadata.split_ascii_whitespace();
            let [Some(_), Some(mode), Some(_), Some(blob), Some(_), None] = [
                columns.next(),
                columns.next(),
                columns.next(),
                columns.next(),
                columns.next(),
                columns.next(),
            ] else {
                return Err(io::Error::other(
                    "Git returned a malformed staged diff entry",
                ));
            };
            if !matches!(mode, "100644" | "100755") {
                continue;
            }
            let path = git_path(path)?;
            if !is_source(&path)
                || selected
                    .as_ref()
                    .is_some_and(|paths| !paths.contains(&path))
            {
                continue;
            }
            if !matches!(blob.len(), 40 | 64) || !blob.bytes().all(|byte| byte.is_ascii_hexdigit())
            {
                return Err(io::Error::other(format!(
                    "Invalid Git blob ID for {path:?}"
                )));
            }
            sources.push(StagedSource {
                path,
                blob: blob.into(),
            });
        }
        sources.sort_by(|a, b| a.path.cmp(&b.path));
        Ok(Self {
            working_directory,
            sources,
        })
    }

    pub fn read(&self, source: &StagedSource) -> io::Result<Vec<u8>> {
        if source.path.to_str().is_none() {
            return Err(io::Error::other("staged source path is not valid UTF-8"));
        }
        git(
            &self.working_directory,
            &["cat-file", "blob", &source.blob],
            &[],
        )
    }
}

fn staged_selectors(working_directory: &Path, paths: &[PathBuf]) -> io::Result<BTreeSet<PathBuf>> {
    let root = git(working_directory, &["rev-parse", "--show-toplevel"], &[])?;
    let root = git_path(root.strip_suffix(b"\n").unwrap_or(&root))?;
    let mut selected = BTreeSet::new();
    for path in paths.iter().filter(|path| is_source(path)) {
        let absolute = std::path::absolute(path)?;
        let mut normalized = PathBuf::new();
        for component in absolute.components() {
            match component {
                Component::CurDir => {}
                Component::ParentDir => {
                    normalized.pop();
                }
                _ => normalized.push(component),
            }
        }
        if let Ok(relative) = normalized.strip_prefix(&root) {
            selected.insert(relative.to_path_buf());
        }
    }
    Ok(selected)
}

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

    /// Read one regular index file even when it is unchanged relative to HEAD.
    pub fn read_regular_file(&self, root: &Path, path: &Path) -> io::Result<Option<Vec<u8>>> {
        let entries = git(
            &self.working_directory,
            &["ls-files", "--stage", "--full-name", "-z"],
            &[&root.join(path)],
        )?;
        if entries.is_empty() {
            return Ok(None);
        }
        let entry = entries
            .strip_suffix(b"\0")
            .filter(|bytes| !bytes.contains(&0))
            .ok_or_else(|| io::Error::other("Expected one resolved staged file"))?;
        let separator = entry
            .iter()
            .position(|&byte| byte == b'\t')
            .ok_or_else(|| io::Error::other("Git returned staged metadata without a path"))?;
        let (metadata, name) = entry.split_at(separator);
        if git_path(&name[1..])? != path {
            return Err(io::Error::other("Expected the exact staged file path"));
        }
        let metadata = str::from_utf8(metadata).map_err(io::Error::other)?;
        let mut fields = metadata.split_ascii_whitespace();
        let (Some("100644" | "100755"), Some(blob), Some("0"), None) =
            (fields.next(), fields.next(), fields.next(), fields.next())
        else {
            return Err(io::Error::other("Expected a regular stage-0 index file"));
        };
        if !matches!(blob.len(), 40 | 64) || !blob.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err(io::Error::other("Invalid Git blob ID for staged file"));
        }
        let contents = git(&self.working_directory, &["cat-file", "blob", blob], &[])?;
        if contents.is_empty() && self.intent_to_add(&root.join(path))? {
            return Ok(None);
        }
        Ok(Some(contents))
    }

    // ls-files reports the empty blob for both "git add -N" and a real empty
    // file. Only the former changes status when Git hides intent-to-add entries.
    fn intent_to_add(&self, path: &Path) -> io::Result<bool> {
        let status = |visibility| {
            git(
                &self.working_directory,
                &[
                    "diff",
                    "--cached",
                    "--name-status",
                    "--no-relative",
                    "--no-renames",
                    visibility,
                    "-z",
                ],
                &[path],
            )
        };
        Ok(status("--ita-visible-in-index")? != status("--ita-invisible-in-index")?)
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

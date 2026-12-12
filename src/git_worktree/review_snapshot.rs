use std::fs;
use std::io::{self, Write};
use std::path::Path;

use serde::{Deserialize, Deserializer, Serialize};

use super::{git, git_path};

#[derive(Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ReviewSnapshot {
    #[serde(deserialize_with = "nullable_base")]
    base: Option<String>,
    staged_diff: String,
}

// Initial commits store null explicitly, so an omitted field is a malformed record.
fn nullable_base<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<String>, D::Error> {
    Option::deserialize(deserializer)
}

impl ReviewSnapshot {
    pub fn read_index() -> io::Result<Self> {
        let cwd = std::env::current_dir()?;
        let merge_head = git(&cwd, &["rev-parse", "--git-path", "MERGE_HEAD"], &[])?;
        let merge_head = git_path(merge_head.strip_suffix(b"\n").unwrap_or(&merge_head))?;
        if cwd.join(merge_head).try_exists()? {
            return Err(io::Error::other(
                "Review snapshots require a single-parent or initial commit, not an in-progress merge.",
            ));
        }
        let head = revision_git(&cwd, &["rev-parse", "--revs-only", "HEAD"])?;
        let base = if head.is_empty() {
            None
        } else {
            Some(object_id(&head)?)
        };
        Self::from_diff(&cwd, base, None)
    }

    pub fn read_commit(revision: &str) -> io::Result<Self> {
        let cwd = std::env::current_dir()?;
        let reference = format!("{revision}^{{commit}}");
        let commit = object_id(&revision_git(
            &cwd,
            &["rev-parse", "--verify", "--end-of-options", &reference],
        )?)?;
        let object = revision_git(&cwd, &["cat-file", "commit", &commit])?;
        let mut parents = object
            .split(|&byte| byte == b'\n')
            .take_while(|line| !line.is_empty())
            .filter_map(|line| line.strip_prefix(b"parent "));
        let base = parents.next().map(object_id).transpose()?;
        if parents.next().is_some() {
            return Err(io::Error::other(
                "Review snapshots do not verify merge commits.",
            ));
        }
        Self::from_diff(&cwd, base, Some(&commit))
    }

    fn from_diff(cwd: &Path, base: Option<String>, commit: Option<&str>) -> io::Result<Self> {
        let object;
        let parent = if let Some(base) = base.as_deref() {
            base
        } else {
            object = object_id(&revision_git(
                cwd,
                &["hash-object", "-t", "tree", "--stdin"],
            )?)?;
            &object
        };

        // An empty order file overrides diff.orderFile without writing into the repository.
        let order = tempfile::NamedTempFile::new()?;
        let order_path = order.path().to_str().ok_or_else(|| {
            io::Error::other("The temporary path used for Git diff ordering is not UTF-8.")
        })?;
        let mut args = vec![
            "diff",
            "--raw",
            "--no-abbrev",
            "--no-relative",
            "--no-renames",
            "--no-ext-diff",
            "--no-textconv",
            "--no-color",
            "--ignore-submodules=none",
            "-z",
            "-O",
            order_path,
        ];
        if commit.is_none() {
            args.extend(["--cached", "--ita-invisible-in-index"]);
        }
        args.push(parent);
        args.extend(commit);
        args.push("--");
        let diff = revision_git(cwd, &args)?;

        let mut fields = diff.split(|&byte| byte == 0);
        while let Some(metadata) = fields.next().filter(|record| !record.is_empty()) {
            if fields.next().is_none() || metadata.ends_with(b" U") {
                return Err(io::Error::other("The index contains unresolved changes."));
            }
        }

        let mut input = tempfile::NamedTempFile::new()?;
        input.write_all(&diff)?;
        let staged_diff = object_id(&git(
            cwd,
            &["--no-optional-locks", "hash-object", "--no-filters"],
            &[input.path()],
        )?)?;
        Ok(Self { base, staged_diff })
    }

    pub fn read_record(path: &Path) -> io::Result<Self> {
        let record: Self = serde_json::from_reader(fs::File::open(path)?)?;
        record.validate()?;
        Ok(record)
    }

    pub fn validate(&self) -> io::Result<()> {
        object_id(self.staged_diff.as_bytes())?;
        if let Some(base) = &self.base {
            object_id(base.as_bytes())?;
            if base.len() != self.staged_diff.len() {
                return Err(io::Error::other(
                    "Review snapshot IDs use different object formats.",
                ));
            }
        }
        Ok(())
    }
}

fn revision_git(cwd: &Path, args: &[&str]) -> io::Result<Vec<u8>> {
    let mut command = vec!["--no-replace-objects", "--no-optional-locks"];
    command.extend_from_slice(args);
    git(cwd, &command, &[])
}

fn object_id(id: &[u8]) -> io::Result<String> {
    let id = id.strip_suffix(b"\n").unwrap_or(id);
    if !matches!(id.len(), 40 | 64) || !id.iter().all(u8::is_ascii_hexdigit) {
        return Err(io::Error::other("Invalid object ID in review snapshot."));
    }
    Ok(String::from_utf8_lossy(id).into_owned())
}

use std::collections::BTreeSet;
use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

pub struct Worktree {
    pub root: PathBuf,
    pub sources: BTreeSet<PathBuf>,
}

fn git_command(dir: &Path) -> Command {
    let mut command = Command::new("git");
    command.current_dir(dir).arg("--literal-pathspecs");
    for (key, _) in std::env::vars_os() {
        if key.as_encoded_bytes().starts_with(b"GIT_TRACE") {
            command.env_remove(key);
        }
    }
    command
}

pub(crate) fn git(dir: &Path, args: &[&str], paths: &[&Path]) -> io::Result<Vec<u8>> {
    let mut command = git_command(dir);
    command.args(args);
    if !paths.is_empty() {
        command.arg("--").args(paths);
    }
    let output = command.output()?;
    // Git can report an incomplete directory walk with a successful status.
    if !output.status.success() || !output.stderr.is_empty() {
        return Err(io::Error::other(format!(
            "git {} failed: {}",
            args[0],
            String::from_utf8_lossy(&output.stderr).trim_end()
        )));
    }
    Ok(output.stdout)
}

#[cfg(unix)]
pub(crate) fn git_path(bytes: &[u8]) -> io::Result<PathBuf> {
    use std::os::unix::ffi::OsStringExt;
    Ok(OsString::from_vec(bytes.to_vec()).into())
}

#[cfg(not(unix))]
pub(crate) fn git_path(bytes: &[u8]) -> io::Result<PathBuf> {
    Ok(OsString::from(str::from_utf8(bytes).map_err(io::Error::other)?).into())
}

/// List tracked files that still exist as regular files in the worktree.
pub fn tracked_regular_files(root: &Path) -> io::Result<BTreeSet<PathBuf>> {
    let entries = git(root, &["ls-files", "--cached", "-z"], &[])?;
    let mut files = BTreeSet::new();
    for entry in entries
        .split(|byte| *byte == 0)
        .filter(|entry| !entry.is_empty())
    {
        let path = git_path(entry)?;
        if is_worktree_file(root, &path)? {
            files.insert(path);
        }
    }
    Ok(files)
}

pub fn is_source(path: &Path) -> bool {
    is_sql(path)
        || path
            .extension()
            .is_some_and(|suffix| suffix == "rs" || suffix == "py")
}

pub fn is_sql(path: &Path) -> bool {
    path.extension()
        .is_some_and(|suffix| suffix.eq_ignore_ascii_case("sql"))
}

pub(crate) fn is_worktree_file(root: &Path, relative: &Path) -> io::Result<bool> {
    let mut path = root.to_path_buf();
    let mut components = relative.components().peekable();
    // Look at ancestors first. A symlink or type change higher in the
    // tree must not turn a now-absent tracked file into an I/O error.
    while let Some(component) = components.next() {
        path.push(component);
        let final_component = components.peek().is_none();
        match fs::symlink_metadata(&path) {
            Ok(metadata) if final_component => return Ok(metadata.is_file()),
            Ok(metadata) if !metadata.is_dir() => return Ok(false),
            Ok(_) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(false),
            Err(error) => return Err(io::Error::other(format!("{relative:?}: {error}"))),
        }
    }
    Ok(false)
}

impl Worktree {
    pub fn root() -> io::Result<PathBuf> {
        let location = git(
            &std::env::current_dir()?,
            &["rev-parse", "--show-toplevel"],
            &[],
        )?;
        let location = location.strip_suffix(b"\n").unwrap_or(&location);
        fs::canonicalize(git_path(location)?)
    }

    pub fn git_dir(root: &Path) -> io::Result<PathBuf> {
        let location = git(root, &["rev-parse", "--absolute-git-dir"], &[])?;
        git_path(location.strip_suffix(b"\n").unwrap_or(&location))
    }

    pub fn discover(selectors: Option<&[PathBuf]>) -> io::Result<Self> {
        Self::discover_at(Self::root()?, selectors)
    }

    pub fn discover_at(root: PathBuf, selectors: Option<&[PathBuf]>) -> io::Result<Self> {
        let paths = selectors.map_or_else(
            || Ok(BTreeSet::new()),
            |paths| relative_selectors(&root, paths),
        )?;
        let mut sources = BTreeSet::new();
        if selectors.is_none() {
            collect_sources(&root, &[], &mut sources)?;
        } else {
            let mut batch = Vec::new();
            let mut bytes = 0;
            for path in &paths {
                // Budget both argument bytes and overhead. In particular,
                // a large JSON config is not limited by the caller's argv.
                let cost = path.as_os_str().as_encoded_bytes().len() + 16;
                if !batch.is_empty() && bytes + cost > 8 * 1024 {
                    collect_sources(&root, &batch, &mut sources)?;
                    batch.clear();
                    bytes = 0;
                }
                batch.push(path.as_path());
                bytes += cost;
            }
            if !batch.is_empty() {
                collect_sources(&root, &batch, &mut sources)?;
            }
        }
        Ok(Self { root, sources })
    }
}

fn collect_sources(
    root: &Path,
    paths: &[&Path],
    sources: &mut BTreeSet<PathBuf>,
) -> io::Result<()> {
    let entries = git(
        root,
        &[
            "ls-files",
            "--cached",
            "--others",
            "--exclude-standard",
            "-z",
        ],
        paths,
    )?;
    for entry in entries
        .split(|byte| *byte == 0)
        .filter(|entry| !entry.is_empty())
    {
        let path = git_path(entry)?;
        if is_source(&path)
            && (paths.is_empty() || paths.binary_search(&path.as_path()).is_ok())
            && is_worktree_file(root, &path)?
        {
            sources.insert(path);
        }
    }
    Ok(())
}

fn relative_selectors(root: &Path, selectors: &[PathBuf]) -> io::Result<BTreeSet<PathBuf>> {
    let mut selected = BTreeSet::new();
    for selector in selectors.iter().filter(|file| is_source(file)) {
        let absolute = std::path::absolute(selector)?;
        let anchor = absolute
            .ancestors()
            .last()
            .ok_or_else(|| io::Error::other("absolute source selector has no filesystem root"))?;
        let from_anchor = absolute.strip_prefix(anchor).map_err(io::Error::other)?;
        // Check the input components before canonicalize can substitute a symlink target.
        if !is_worktree_file(anchor, from_anchor)? {
            continue;
        }
        let canonical = match fs::canonicalize(&absolute) {
            Ok(path) => path,
            Err(error)
                if matches!(
                    error.kind(),
                    io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
                ) =>
            {
                continue;
            }
            Err(error) => return Err(io::Error::other(format!("{selector:?}: {error}"))),
        };
        if let Ok(relative) = canonical.strip_prefix(root)
            && is_source(relative)
        {
            selected.insert(relative.to_path_buf());
        }
    }
    Ok(selected)
}

mod staged;
pub use staged::{StagedFiles, StagedSource};

mod migration_history;
pub use migration_history::{MigrationHistoryReview, check_migration_history};

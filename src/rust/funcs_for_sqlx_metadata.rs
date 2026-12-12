use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::Deserialize;

use crate::git_worktree::tracked_paths;

#[derive(Deserialize)]
struct CargoLocation {
    root: PathBuf,
}

pub struct SqlxMetadataFinding {
    pub path: PathBuf,
    pub cause: &'static str,
}

pub fn sqlx_workspace_root(manifest: &Path) -> io::Result<PathBuf> {
    let output = Command::new("cargo")
        .args([
            "locate-project",
            "--workspace",
            "--message-format",
            "json",
            "--manifest-path",
        ])
        .arg(manifest)
        .output()?;
    if !output.status.success() {
        return Err(io::Error::other(format!(
            "cargo locate-project failed: {}",
            String::from_utf8_lossy(&output.stderr).trim_end()
        )));
    }
    let location: CargoLocation = serde_json::from_slice(&output.stdout)?;
    location
        .root
        .parent()
        .map(Path::to_path_buf)
        .ok_or_else(|| io::Error::other("Cargo did not provide a workspace directory"))
}

fn is_query_metadata(path: &Path) -> bool {
    path.extension().is_some_and(|ext| ext == "json")
        && path
            .file_name()
            .is_some_and(|name| name.as_encoded_bytes().starts_with(b"query-"))
}

pub fn check_sqlx_metadata(workspace: &Path) -> io::Result<Vec<SqlxMetadataFinding>> {
    let relative = Path::new(".sqlx");
    let directory = workspace.join(relative);
    match fs::symlink_metadata(&directory) {
        Ok(metadata) if metadata.is_dir() => {}
        Ok(_) => return Ok(vec![missing_metadata(directory)]),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Ok(vec![missing_metadata(directory)]);
        }
        Err(error) => return Err(error),
    }
    let tracked = tracked_paths(workspace, relative)?;
    let mut found_query = false;
    let mut findings = Vec::new();
    for entry in fs::read_dir(&directory)? {
        let entry = entry?;
        let path = entry.path();
        if !is_query_metadata(&path) {
            continue;
        }
        if path.to_str().is_none() {
            return Err(io::Error::other(format!(
                "metadata path is not valid UTF-8: {path:?}"
            )));
        }
        found_query = true;
        let cause = if !entry.file_type()?.is_file() {
            "SQLx query metadata must be a regular file."
        } else if !tracked.contains(&relative.join(entry.file_name())) {
            "SQLx query metadata is not in the Git index."
        } else {
            continue;
        };
        findings.push(SqlxMetadataFinding { path, cause });
    }
    if !found_query {
        findings.push(missing_metadata(directory));
    }
    findings.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(findings)
}

fn missing_metadata(path: PathBuf) -> SqlxMetadataFinding {
    SqlxMetadataFinding {
        path,
        cause: "The Cargo workspace root needs a .sqlx directory with query metadata.",
    }
}

use std::io;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::Deserialize;

#[derive(Deserialize)]
pub(crate) struct RuffFinding {
    pub(crate) filename: PathBuf,
    pub(crate) location: RuffLocation,
    pub(crate) code: String,
    pub(crate) message: String,
}

#[derive(Deserialize)]
pub(crate) struct RuffLocation {
    pub(crate) row: NonZeroUsize,
}

pub(crate) fn run_ruff(
    executable: &Path,
    files: &[PathBuf],
    mode: &[&str],
) -> io::Result<Vec<RuffFinding>> {
    let output = Command::new(executable)
        .args(mode)
        .args([
            "--no-cache",
            "--no-force-exclude",
            "--output-format",
            "json",
            "--",
        ])
        .args(files)
        .output()
        .map_err(|error| io::Error::other(format!("could not run Ruff: {error}")))?;
    if !matches!(output.status.code(), Some(0 | 1)) {
        return Err(io::Error::other(format!(
            "Ruff failed ({}): {}",
            output.status,
            String::from_utf8_lossy(&output.stderr).trim_end()
        )));
    }
    let results: Vec<RuffFinding> = serde_json::from_slice(&output.stdout)?;
    if output.status.success() != results.is_empty() {
        return Err(io::Error::other(
            "Ruff exit status and JSON findings disagree.",
        ));
    }
    if let Some(error) = results
        .iter()
        .find(|result| result.code == "invalid-syntax")
    {
        return Err(io::Error::other(format!(
            "{}:{}: {}",
            error.filename.display(),
            error.location.row,
            error.message
        )));
    }
    Ok(results)
}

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
    const PATH_ARGUMENT_BUDGET: usize = 8 * 1024;
    let mut results = Vec::new();
    let mut start = 0;
    let mut bytes = 0;
    for (index, path) in files.iter().enumerate() {
        let cost = path.as_os_str().as_encoded_bytes().len() + 16;
        if index > start && bytes + cost > PATH_ARGUMENT_BUDGET {
            run_ruff_batch(executable, &files[start..index], mode, &mut results)?;
            start = index;
            bytes = 0;
        }
        bytes += cost;
    }
    run_ruff_batch(executable, &files[start..], mode, &mut results)?;
    Ok(results)
}

fn run_ruff_batch(
    executable: &Path,
    files: &[PathBuf],
    mode: &[&str],
    findings: &mut Vec<RuffFinding>,
) -> io::Result<()> {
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
        .output();
    let output = match output {
        Ok(output) => output,
        Err(error) if error.kind() == io::ErrorKind::ArgumentListTooLong && files.len() > 1 => {
            let (first, second) = files.split_at(files.len() / 2);
            run_ruff_batch(executable, first, mode, findings)?;
            return run_ruff_batch(executable, second, mode, findings);
        }
        Err(error) => return Err(io::Error::other(format!("could not run Ruff: {error}"))),
    };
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
    findings.extend(results);
    Ok(())
}

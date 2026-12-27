//! theme: pytest
//! Run the selected Python test suite in the project that owns the discovered configuration.

use std::io;
use std::path::Path;
use std::process::Command;

const PYTHON: &str = "python3";
const MODULE: &[&str] = &["-m", "pytest"];

pub(crate) fn run_pytest(root: &Path) -> io::Result<()> {
    let output = Command::new(PYTHON)
        .current_dir(root)
        .args(MODULE)
        .output()
        .map_err(|error| io::Error::other(format!("Could not start python3 -m pytest: {error}")))?;
    // Pytest distinguishes clean runs from collection failures and empty suites.
    if output.status.success() {
        // Keep successful runner output out of the JSON diagnostic stream.
        return Ok(());
    }
    Err(io::Error::other(format!(
        "python3 -m pytest failed ({}):\n{}{}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    )))
}

#[cfg(test)]
mod tests_for_run_pytest;

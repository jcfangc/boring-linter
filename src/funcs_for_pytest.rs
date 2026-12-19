use std::io;
use std::path::Path;
use std::process::Command;

pub(crate) fn run_pytest(root: &Path) -> io::Result<()> {
    let output = Command::new("python3")
        .current_dir(root)
        .args(["-m", "pytest"])
        .output()
        .map_err(|error| io::Error::other(format!("Could not start python3 -m pytest: {error}")))?;
    if output.status.success() {
        return Ok(());
    }
    Err(io::Error::other(format!(
        "python3 -m pytest failed ({}):\n{}{}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    )))
}

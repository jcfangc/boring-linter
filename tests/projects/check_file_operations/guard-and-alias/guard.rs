use std::fs::{remove_file as unlink, remove_dir_all as purge};
fn publish(path: &std::path::Path, other: &std::path::Path) -> std::io::Result<()> {
    if path.exists() { return Ok(()); }
    unlink(path)?;
    if other.is_file() {
        // boring:reason[105] The fixture owner controls all entries.
        purge(other)?;
    }
    // boring:reason[100] Cannot override deletion errors here.
    let _ = unlink(other);
    Ok(())
}

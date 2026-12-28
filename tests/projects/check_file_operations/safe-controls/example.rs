use std::fs::{self, File, OpenOptions};
fn save(path: &std::path::Path) -> std::io::Result<()> {
    let hint = "fs::remove_dir_all(path).ok()";
    fixture.write(path, b"data");
    let mut out = OpenOptions::new().write(true).create_new(true).open(path)?;
    out.write_all(b"new")?;
    out.sync_all()?;
    fs::remove_file(path)?;
    Ok(())
}

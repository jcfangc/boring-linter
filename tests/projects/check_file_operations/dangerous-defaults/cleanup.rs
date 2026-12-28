use std::fs::{self, remove_dir_all as erase, File, OpenOptions};
use std::path::PathBuf;
fn cleanup(path: &std::path::Path) -> std::io::Result<()> {
    let staging = PathBuf::new();
    if staging.exists() {
        let _ = erase(&staging);
    }
    fs::remove_file(path).ok();
    fs::write(path, b"data");
    let mut out = File::create(path)?;
    let _ = out.write_all(b"data");
    out.flush().ok();
    drop(out.sync_all());
    fs::rename(path, "latest")?;
    OpenOptions::new().write(true).truncate(true).open(path)?;
    Ok(())
}

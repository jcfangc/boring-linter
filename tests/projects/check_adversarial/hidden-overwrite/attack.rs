use std::fs::{File as Output, copy as backup};
fn save(p: &str, src: &str) -> std::io::Result<()> {
    Output::create(p)?;
    backup(src,p)?;
    Ok(())
}

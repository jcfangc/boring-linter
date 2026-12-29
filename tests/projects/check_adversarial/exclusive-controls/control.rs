fn save(p: &std::path::Path) -> std::io::Result<()> {
    let file = std::fs::OpenOptions::new().truncate(true).write(true).create_new(true).open(p)?;
    file.sync_all()
}
fn append_existing(p: &str) -> std::io::Result<()> {
    std::fs::OpenOptions::new().append(true).open(p)?;
    std::fs::OpenOptions::new().create(true).create_new(true).write(true).open(p)?;
    std::fs::OpenOptions::new().create(true).create(false).append(true).open(p)?;
    Ok(())
}

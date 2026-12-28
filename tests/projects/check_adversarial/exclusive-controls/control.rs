fn save(p: &std::path::Path) -> std::io::Result<()> {
    let file = std::fs::OpenOptions::new().truncate(true).write(true).create_new(true).open(p)?;
    file.sync_all()
}

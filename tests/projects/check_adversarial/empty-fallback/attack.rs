fn clean(p: Option<std::path::PathBuf>) -> std::io::Result<()> {
    let target = p.unwrap_or_default();
    std::fs::remove_file(target)
}

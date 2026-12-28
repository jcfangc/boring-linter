fn publish(src: &std::path::Path, dst: &std::path::Path) -> std::io::Result<()> {
    if dst.exists() {return Ok(());}
    std::fs::rename(src,dst)
}

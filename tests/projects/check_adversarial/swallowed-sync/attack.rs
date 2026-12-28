fn save(f: &std::fs::File) {
    let _ = f.sync_data();
    drop(f.sync_all().ok());
}

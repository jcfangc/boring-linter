use super::*;
const QUERY: &str = "SELECT 1";
const CACHE: &str = ".sqlx";
const METADATA: &[u8] = b"{}";
#[test]
fn cache_retains_first_failure_within_one_scan() {
    let root = tempfile::tempdir().unwrap();
    let hash = digest(QUERY);
    let path = Path::new(CACHE).join(format!("query-{hash}.json"));
    std::fs::create_dir(root.path().join(CACHE)).unwrap();
    std::io::Write::write_all(
        &mut std::fs::File::create_new(root.path().join(&path)).unwrap(),
        METADATA,
    )
    .unwrap();
    let mut cache = OfflineCache::new(root.path());
    cache.tracked = Some([path.clone()].into());
    let first = cache.problem(&hash).unwrap();
    assert!(first.is_some());
    std::fs::remove_file(root.path().join(path)).unwrap();
    assert_eq!(cache.problem(&hash).unwrap(), first);
    // boring:reason[51] Both lookups must use the same cache across removal of the temporary file.
}
proptest::proptest! {
    #![proptest_config(proptest::test_runner::Config::with_cases(12))]
    #[test]
    fn filename_and_hash_cannot_hide_stale_text(id in 2u16..900, stale in proptest::bool::ANY) {
        let root = tempfile::tempdir().unwrap();
        let hash = digest(QUERY);
        let path = Path::new(CACHE).join(format!("query-{hash}.json"));
        std::fs::create_dir(root.path().join(CACHE)).unwrap();
        let query = if stale {format!("SELECT {id}")} else {QUERY.to_owned()};
        let meta = serde_json::json!({"query":query,"hash":hash,"describe":{},"db_name":"PostgreSQL"});
        std::fs::write(root.path().join(&path),meta.to_string()).unwrap();
        let mut cache = OfflineCache::new(root.path());
        cache.tracked = Some([path].into());
        assert_eq!(cache.problem(&hash).unwrap().is_some(),stale);
    }
}

use super::*;
const ROOT: &str = "workspace";
#[test]
fn no_git_inventory_before_first_macro() {
    let cache = OfflineCache::new(Path::new(ROOT));
    assert!(cache.tracked.is_none() && cache.results.is_empty());
}
proptest::proptest! {
    #[test]
    fn new_scan_never_inherits_previous_files(name in "query_[a-z]+") {
        let root = Path::new(ROOT);
        let mut first = OfflineCache::new(root);
        first.record(Path::new(&name), "SELECT 1");
        assert_eq!(first.hashes.len(), 1);
        let next = OfflineCache::new(root);
        assert!(next.hashes.is_empty());
        assert!(next.references.is_empty());
    }
}

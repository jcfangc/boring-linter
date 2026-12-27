use super::SharedWrites;
#[test]
fn partial_scan_starts_without_package_evidence() {
    let index = SharedWrites::new(None);
    assert!(index.root.is_none());
    assert!(index.bases.is_empty());
    assert!(index.columns.is_empty());
}
proptest::proptest! {
    #[test]
    fn full_scan_retains_exact_root(name in "member_[a-z]{1,10}") {
        let path = std::path::Path::new(&name);
        let index = SharedWrites::new(Some(path));
        assert_eq!(index.root, Some(path));
        assert!(index.bases.is_empty());
    }
}

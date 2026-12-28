//! A repository without a manifest still owns files at its root.
use super::test_packages;
use std::path::PathBuf;
const CARGO: &str = "Cargo.toml";
const MALFORMED: &str = "[";
#[test]
fn malformed_manifests_do_not_become_synthetic_packages() {
    let root = tempfile::tempdir().unwrap();
    std::io::Write::write_all(
        &mut std::fs::File::create_new(root.path().join(CARGO)).unwrap(),
        MALFORMED.as_bytes(),
    )
    .unwrap();
    assert!(test_packages(root.path()).is_err());
}
proptest::proptest! {
    #[test]
    fn unrelated_directories_never_become_members(name in "[a-z]{1,12}") {
        let root=tempfile::tempdir().unwrap();
        let child=root.path().join(name);
        std::fs::create_dir(&child).unwrap();
        std::fs::write(child.join(CARGO),MALFORMED).unwrap();
        let packages=test_packages(root.path()).unwrap();
        assert_eq!(packages.len(),1);
        assert!(packages[&PathBuf::new()].is_none());
    }
}

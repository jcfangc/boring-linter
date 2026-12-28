//! Inline ranges share one syntax inventory per physical document.
use super::test_support_for_check_shared_items::*;
use super::*;
const FILE: &str = "lib.rs";
const BROKEN: &str = "mod {";
const SINGLE: usize = 1;

#[test]
fn parse_failures_are_visible() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join(FILE);
    std::io::Write::write_all(
        &mut std::fs::File::create_new(&path).unwrap(),
        BROKEN.as_bytes(),
    )
    .unwrap();
    assert!(index_modules(std::iter::once(range(&path, SINGLE))).is_err());
}

proptest::proptest! {
    #![proptest_config(proptest::test_runner::Config::with_cases(16))]
    #[test]
    fn range_count_does_not_duplicate_items(count in 1usize..20) {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join(FILE);
        std::fs::write(&path, "const K:u8=0;").unwrap();
        let files = index_modules((0..count).map(|i| range(&path, i))).unwrap();
        assert_eq!(files.len(), 1);
        assert_eq!(files.values().next().unwrap().items.constants.len(), 1);
        assert_eq!(files.values().next().unwrap().modules.len(), count);
    }
}

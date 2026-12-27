//! Recognize database targets by whole components, including member packages.
use super::database_test;
use std::path::Path;
const TARGET: &str = "store/tests/databases.rs";
const LOOKALIKE: &str = "store/tests/databases.rs/child.rs";
#[test]
fn standalone_target_requires_an_exact_suffix() {
    assert!(database_test(Path::new(TARGET)));
    assert!(!database_test(Path::new(LOOKALIKE)));
}
proptest::proptest! {
    #[test]
    fn nearby_directories_are_not_suites(kind in "databases|migrations", suffix in "[a-z]{0,5}") {
        let file=format!("store/tests/{kind}{suffix}/nested/test.rs");
        assert_eq!(database_test(Path::new(&file)),suffix.is_empty());
    }
}

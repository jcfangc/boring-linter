//! The reserved migration suite takes precedence over its directory.
use super::test_rule;
use std::path::Path;
const HISTORY: &str = "tests/migrations/tests_for_all_migrations.rs";
#[test]
fn suite_is_not_an_individual_migration() {
    assert_eq!(test_rule(Path::new(HISTORY)), Some(63));
}
proptest::proptest! {
    #[test]
    fn only_exact_directories_claim_test_modules(name in "[a-z]+") {
        assert_eq!(test_rule(Path::new(&format!("tests/databases/tests_for_{name}.rs"))),Some(61));
        assert_eq!(test_rule(Path::new(&format!("tests/migrations/tests_for_{name}.rs"))),Some(62));
        assert_eq!(test_rule(Path::new(&format!("tests/migrations-old/tests_for_{name}.rs"))),None);
    }
}

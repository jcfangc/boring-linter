//! Reversible migration filenames retain their direction.
use super::migration_test;
use std::path::Path;
const NESTED: &str = "migrations/fixtures/1_seed.sql";
#[test]
fn nested_files_do_not_claim_a_test() {
    assert!(migration_test(Path::new(NESTED)).is_none());
}
proptest::proptest! {
    #[test]
    fn direction_remains_in_module_name(version in proptest::num::u32::ANY, direction in "up|down") {
        let file = format!("migrations/{version}_change.{direction}.sql");
        let mirror = format!("tests/migrations/tests_for_{version}_change_{direction}.rs");
        assert_eq!(migration_test(Path::new(&file)).as_deref(),Some(Path::new(&mirror)));
    }
}

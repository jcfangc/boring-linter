//! A narrow selector still covers the matching companion and package history.
use super::{OPERATION, SUITE, selected_pair};
use std::path::Path;
const SQL: &str = "a/find.sql";
const RUST: &str = "a/find.rs";
const TEST: &str = "tests_for_find.rs";
#[test]
fn sql_selects_the_rust_owner() {
    assert!(selected_pair(
        &[SQL.into()].into(),
        Path::new(""),
        OPERATION,
        Path::new(RUST),
        Path::new(TEST)
    ));
}
proptest::proptest! {
    #[test]
    fn history_stays_in_one_member(a in 0u8..8,b in 0u8..8) {
        let source=format!("{a}/migrations/1_create.sql");
        let suite=format!("{b}/tests/migrations/tests_for_all_migrations.rs");
        assert_eq!(selected_pair(&[source.into()].into(),Path::new(&b.to_string()),SUITE,Path::new(&suite),Path::new(&suite)),a==b);
    }
}

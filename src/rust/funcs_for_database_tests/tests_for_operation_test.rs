//! SQL and Rust implementations share one mirror at exactly the supported depth.
use super::operation_test;
use std::path::Path;
const NESTED: &str = "src/databases/query/a/sub/find.rs";
const DECLARATION: &str = "databases/mutation/a/mod.rs";
#[test]
fn modules_and_nested_sources_are_not_operations() {
    assert!(operation_test(Path::new(NESTED)).is_none());
    assert!(operation_test(Path::new(DECLARATION)).is_none());
}
proptest::proptest! {
    #[test]
    fn preserves_owner_and_kind(kind in "query|mutation", table in "[a-z]{1,8}", suffix in "[0-9]+", ext in "sql|SQL|rs", prefix in "(src/)?") {
        let path = format!("{prefix}databases/{kind}/{table}/run{suffix}.{ext}");
        let expected = format!("tests/databases/{kind}/{table}/tests_for_run{suffix}.rs");
        assert_eq!(operation_test(Path::new(&path)).as_deref(), Some(Path::new(&expected)));
    }
}

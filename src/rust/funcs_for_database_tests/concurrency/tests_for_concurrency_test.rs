//! Concurrency and ordinary tests use different names in the same directory.
use super::concurrency_test;
use std::path::Path;
const MODULE: &str = "databases/query/users/mod.rs";
#[test]
fn module_files_have_no_concurrency_mirror() {
    assert!(concurrency_test(Path::new(MODULE)).is_none());
}
proptest::proptest! {
    #[test]
    fn preserves_kind_table_and_operation(kind in "query|mutation", table in "[a-z]+", op in "write_[a-z]+", ext in "rs|SQL|sql", prefix in "(src/)?") {
        let path=format!("{prefix}databases/{kind}/{table}/{op}.{ext}");
        let expected=format!("tests/databases/{kind}/{table}/concurrency_tests_for_{op}.rs");
        assert_eq!(concurrency_test(Path::new(&path)).as_deref(),Some(Path::new(&expected)));
    }
}

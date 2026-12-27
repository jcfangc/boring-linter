use super::*;
#[test]
fn reject_module_entry_but_keep_invalid_categories() {
    assert_eq!(
        operation_kind(Path::new("src/databases/query/t/mod.rs")),
        None
    );
    assert_eq!(
        operation_kind(Path::new("databases/other/t/read.sql")),
        Some(OperationKind::Other)
    );
}
proptest::proptest! {
    #[test]
    fn test_mirrors_do_not_define_operations(member in "pkg_[a-z]{1,8}") {
        let path = format!("{member}/tests/databases/query/t/run.sql");
        assert_eq!(operation_kind(Path::new(&path)), None);
    }
}

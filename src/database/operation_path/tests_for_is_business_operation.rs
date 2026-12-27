use super::*;
#[test]
fn reject_undeclared_category() {
    assert!(!is_business_operation(Path::new(
        "databases/read/t/read.sql"
    )));
}
proptest::proptest! {
    #[test]
    fn both_business_categories_qualify(kind in "query|mutation", table in "t_[a-z]{1,8}") {
        let path = format!("src/databases/{kind}/{table}/run.rs");
        assert!(is_business_operation(Path::new(&path)));
    }
}

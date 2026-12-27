use super::{OperationKind, test_support_for_collect::verify};
const SQL: &str = "COPY (SELECT * FROM apples) TO STDOUT";
const EXPECTED: &[&str] = &["apples"];
#[test]
fn copy_query_visits_nested_source() {
    verify(OperationKind::Query, SQL, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn copy_table_keeps_source(name in "rel_[a-z]{1,10}") {
        let sql = format!("COPY {name} TO STDOUT");
        verify(OperationKind::Query, &sql, &[name.as_str()]);
    }
}

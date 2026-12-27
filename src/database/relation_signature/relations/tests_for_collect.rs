use super::{OperationKind, test_support_for_collect::verify};
const SQL: &str = "EXPLAIN SELECT * FROM hidden";
#[test]
fn plain_explain_is_neutral() {
    verify(OperationKind::Query, SQL, &[]);
}
proptest::proptest! {
    #[test]
    fn analyze_executes_query(name in "rel_[a-z]{1,10}") {
        let sql = format!("EXPLAIN ANALYZE SELECT * FROM {name}");
        verify(OperationKind::Query, &sql, &[name.as_str()]);
    }
}

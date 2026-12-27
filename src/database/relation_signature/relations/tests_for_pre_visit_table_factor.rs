use super::{OperationKind, test_support_for_collect::verify};
const SQL: &str = "SELECT * FROM generate_series(1,10) AS s";
#[test]
fn table_function_is_not_a_relation() {
    verify(OperationKind::Query, SQL, &[]);
}
proptest::proptest! {
    #[test]
    fn joins_deduplicate_tables(name in "rel_[a-z]{1,10}") {
        let sql = format!("SELECT * FROM {name} a JOIN {name} b ON TRUE");
        verify(OperationKind::Query, &sql, &[name.as_str()]);
    }
}

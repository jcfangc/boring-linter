use super::{OperationKind, test_support_for_collect::verify};
const SQL: &str = "WITH t AS (SELECT * FROM seed) SELECT * FROM (SELECT * FROM t) AS q";
const EXPECTED: &[&str] = &["seed"];
#[test]
fn nested_query_sees_outer_cte() {
    verify(OperationKind::Query, SQL, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn inner_alias_shadows_physical_name(name in "rel_[a-z]{1,10}") {
        let sql = format!("SELECT * FROM (WITH {name} AS (SELECT 1) SELECT * FROM {name}) AS q");
        verify(OperationKind::Query, &sql, &[]);
    }
}

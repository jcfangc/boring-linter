use super::{OperationKind, test_support_for_collect::verify};
const SQL: &str = "SELECT * FROM (WITH t AS (SELECT 1) SELECT * FROM t) AS q JOIN t ON TRUE";
const EXPECTED: &[&str] = &["t"];
#[test]
fn nested_alias_does_not_leak() {
    verify(OperationKind::Query, SQL, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn sibling_query_starts_fresh(name in "rel_[a-z]{1,10}") {
        let sql = format!("SELECT (WITH {name} AS (SELECT 1) SELECT 1 FROM {name}), (SELECT 1 FROM {name})");
        verify(OperationKind::Query, &sql, &[name.as_str()]);
    }
}

use super::{test_support_for_collect::inspect, *};
const AMBIGUOUS_SQL: &str = r#"SELECT * FROM "a.b""#;
#[test]
fn quoted_dot_cannot_impersonate_schema() {
    let result = inspect(OperationKind::Query, AMBIGUOUS_SQL);
    assert!(result.names.is_empty());
    assert!(result.unrepresentable.contains("\"a.b\""));
}
proptest::proptest! {
    #[test]
    fn quoted_identifier_preserves_case(name in "T[A-Za-z]{1,9}") {
        let sql = format!(r#"SELECT * FROM "{name}""#);
        assert!(inspect(OperationKind::Query,&sql).names.contains(&name));
    }
}

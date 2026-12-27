use super::{OperationKind, test_support_for_collect::verify};
const SQL: &str = "DELETE FROM apples USING pears WHERE TRUE";
const EXPECTED: &[&str] = &["apples"];
#[test]
fn using_is_not_a_target() {
    verify(OperationKind::Mutation, SQL, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn delete_alias_keeps_actual_target(name in "rel_[a-z]{1,10}") {
        let sql = format!("DELETE FROM {name} AS t WHERE TRUE");
        verify(OperationKind::Mutation, &sql, &[name.as_str()]);
    }
}

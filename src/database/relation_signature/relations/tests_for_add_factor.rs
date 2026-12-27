use super::{OperationKind, test_support_for_collect::verify};
const SQL: &str = "UPDATE inventory SET qty=1 FROM supplier";
const EXPECTED: &[&str] = &["inventory"];
#[test]
fn update_ignores_from() {
    verify(OperationKind::Mutation, SQL, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn target_alias_never_replaces_table(name in "rel_[a-z]{1,10}") {
        let sql = format!("UPDATE {name} AS t SET qty=0");
        verify(OperationKind::Mutation, &sql, &[name.as_str()]);
    }
}

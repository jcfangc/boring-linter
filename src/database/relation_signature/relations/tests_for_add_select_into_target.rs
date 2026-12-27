use super::{OperationKind, test_support_for_collect::verify};
const SQL: &str = "SELECT * INTO cache.snapshot FROM source_rows";
const EXPECTED: &[&str] = &["cache.snapshot"];
#[test]
fn qualified_into_keeps_schema() {
    verify(OperationKind::Mutation, SQL, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn into_excludes_input(name in "rel_[a-z]{1,10}") {
        let sql = format!("SELECT * INTO {name} FROM source_rows");
        verify(OperationKind::Mutation, &sql, &[name.as_str()]);
    }
}

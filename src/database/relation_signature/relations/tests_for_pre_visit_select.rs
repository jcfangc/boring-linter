use super::{OperationKind, test_support_for_collect::verify};
const SQL: &str = "SELECT * FROM source_rows";
#[test]
fn plain_select_has_no_write() {
    verify(OperationKind::Mutation, SQL, &[]);
}
proptest::proptest! {
    #[test]
    fn literal_selection_can_create_table(name in "rel_[a-z]{1,10}") {
        let sql = format!("SELECT 1 AS id INTO {name}");
        verify(OperationKind::Mutation, &sql, &[name.as_str()]);
    }
}

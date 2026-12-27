use super::{OperationKind, test_support_for_collect::verify};
const SQL: &str =
    "WITH changed AS (DELETE FROM apples RETURNING *) INSERT INTO archive SELECT * FROM changed";
const EXPECTED: &[&str] = &["apples", "archive"];
#[test]
fn cte_write_is_visited() {
    verify(OperationKind::Mutation, SQL, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn insert_select_excludes_reads(name in "rel_[a-z]{1,10}") {
        let sql = format!("INSERT INTO {name} SELECT * FROM source_rows");
        verify(OperationKind::Mutation, &sql, &[name.as_str()]);
    }
}

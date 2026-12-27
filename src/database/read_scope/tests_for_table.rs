use super::test_support_for_read_scope::verify;
const SQL: &str = "TABLE sales.orders";
const EXPECTED: &[&str] = &["sales.orders"];
#[test]
fn table_command_preserves_schema() {
    verify(SQL, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn table_command_uses_visible_alias(name in "rel_[a-z]{1,10}") {
        let sql = format!("WITH {name} AS (SELECT * FROM base_rows) TABLE {name}");
        verify( &sql, &["base_rows"]);
    }
}

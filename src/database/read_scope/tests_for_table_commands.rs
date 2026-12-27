use super::test_support_for_read_scope::verify;
const SQL: &str = "TABLE apples UNION ALL TABLE pears";
const EXPECTED: &[&str] = &["apples", "pears"];
#[test]
fn set_operands_contribute_both_tables() {
    verify(SQL, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn mixed_set_keeps_both_sides(name in "rel_[a-z]{1,10}") {
        let sql = format!("SELECT * FROM base_rows EXCEPT TABLE {name}");
        verify( &sql, &["base_rows",name.as_str()]);
    }
}

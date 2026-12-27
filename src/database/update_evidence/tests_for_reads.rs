use super::test_support_for_unchecked::check;
const SQL: &str = r#"UPDATE t SET qty=coalesce(reserved,qty)"#;
const PARAMETERS: &[&str] = &[];
const CALCULATIONS: &[&str] = &["qty"];

#[test]
fn same_column_in_second_argument() {
    check(SQL, PARAMETERS, CALCULATIONS);
}

proptest::proptest! {
    #[test]
    fn only_requested_name_matters(name in "field_[a-z]{1,10}") {
        let sql = format!("UPDATE t SET {name}=coalesce(a,b,c)");
        check(&sql, &[], &[]);
    }
}

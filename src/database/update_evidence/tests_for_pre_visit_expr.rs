use super::test_support_for_unchecked::check;
const SQL: &str = r#"UPDATE t SET qty=reserved+1"#;
const PARAMETERS: &[&str] = &[];
const CALCULATIONS: &[&str] = &[];

#[test]
fn different_column_is_not_a_self_read() {
    check(SQL, PARAMETERS, CALCULATIONS);
}

proptest::proptest! {
    #[test]
    fn function_argument_is_a_read(name in "field_[a-z]{1,10}") {
        let sql = format!("UPDATE t SET {name}=abs({name})");
        check(&sql, &[], &[name.as_str()]);
    }
}

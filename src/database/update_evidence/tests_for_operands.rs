use super::test_support_for_unchecked::check;
const SQL: &str = r#"UPDATE t SET qty=$1 WHERE $2=qty"#;
const PARAMETERS: &[&str] = &[];
const CALCULATIONS: &[&str] = &[];

#[test]
fn reversed_parameter_checks_old_value() {
    check(SQL, PARAMETERS, CALCULATIONS);
}

proptest::proptest! {
    #[test]
    fn self_comparison_is_not_independent(name in "field_[a-z]{1,10}") {
        let sql = format!("UPDATE t SET {name}=$1 WHERE {name}={name}");
        check(&sql, &[name.as_str()], &[]);
    }
}

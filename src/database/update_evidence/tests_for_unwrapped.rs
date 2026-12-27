use super::test_support_for_unchecked::check;
const SQL: &str = r#"UPDATE t SET qty=(($1)::int)"#;
const PARAMETERS: &[&str] = &["qty"];
const CALCULATIONS: &[&str] = &[];

#[test]
fn cast_parameter() {
    check(SQL, PARAMETERS, CALCULATIONS);
}

proptest::proptest! {
    #[test]
    fn wrapped_calculation(name in "field_[a-z]{1,10}") {
        let sql = format!("UPDATE t SET {name}=(({name}+1)::int)");
        check(&sql, &[], &[name.as_str()]);
    }
}

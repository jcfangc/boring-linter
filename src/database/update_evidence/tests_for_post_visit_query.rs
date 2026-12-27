use super::test_support_for_unchecked::check;
const SQL: &str = r#"UPDATE t SET qty=(SELECT 1)+qty"#;
const PARAMETERS: &[&str] = &[];
const CALCULATIONS: &[&str] = &["qty"];

#[test]
fn outer_scope_resumes_after_subquery() {
    check(SQL, PARAMETERS, CALCULATIONS);
}

proptest::proptest! {
    #[test]
    fn outer_read_after_multiple_scopes(name in "field_[a-z]{1,10}") {
        let sql = format!("UPDATE t SET {name}=(SELECT (SELECT 1))+{name}");
        check(&sql, &[], &[name.as_str()]);
    }
}

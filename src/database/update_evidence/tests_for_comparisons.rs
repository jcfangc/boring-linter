use super::test_support_for_unchecked::check;
const SQL: &str = r#"UPDATE t SET qty=qty+1 WHERE (id,qty)>(1,2)"#;
const PARAMETERS: &[&str] = &[];
const CALCULATIONS: &[&str] = &["qty"];

#[test]
fn lexicographic_range_does_not_check_each_column() {
    check(SQL, PARAMETERS, CALCULATIONS);
}

proptest::proptest! {
    #[test]
    fn between_requires_two_bounds(name in "field_[a-z]{1,10}") {
        let sql = format!("UPDATE t SET {name}={name}+1 WHERE {name} BETWEEN 1 AND limit_col");
        check(&sql, &[], &[name.as_str()]);
    }
}

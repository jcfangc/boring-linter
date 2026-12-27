use super::test_support_for_unchecked::check;
const SQL: &str = r#"UPDATE t SET qty=$1 FROM f WHERE f.qty=$2"#;
const PARAMETERS: &[&str] = &["qty"];
const CALCULATIONS: &[&str] = &[];

#[test]
fn joined_source_does_not_guard() {
    check(SQL, PARAMETERS, CALCULATIONS);
}

proptest::proptest! {
    #[test]
    fn target_suffix_is_allowed(name in "field_[a-z]{1,10}") {
        let sql = format!("UPDATE warehouse.{name} SET qty=$1 WHERE {name}.qty=$2");
        check(&sql, &[], &[]);
    }
}

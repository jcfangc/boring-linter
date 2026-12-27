use super::test_support_for_unchecked::check;
const SQL: &str = r#"UPDATE t SET (a,b)=row(a+1,$2)"#;
const PARAMETERS: &[&str] = &["b"];
const CALCULATIONS: &[&str] = &["a"];

#[test]
fn row_fields_have_distinct_effects() {
    check(SQL, PARAMETERS, CALCULATIONS);
}

proptest::proptest! {
    #[test]
    fn tuple_order_is_preserved(name in "field_[a-z]{1,10}") {
        let sql = format!("UPDATE t SET ({name},b)=($2,b-1)");
        check(&sql, &[name.as_str()], &["b"]);
    }
}

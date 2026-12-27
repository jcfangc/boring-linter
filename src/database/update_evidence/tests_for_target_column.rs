use super::test_support_for_unchecked::check;
const SQL: &str = r#"UPDATE t SET address.city=$1"#;
const PARAMETERS: &[&str] = &["address"];
const CALCULATIONS: &[&str] = &[];

#[test]
fn composite_root() {
    check(SQL, PARAMETERS, CALCULATIONS);
}

proptest::proptest! {
    #[test]
    fn composite_field_keeps_root(name in "field_[a-z]{1,10}") {
        let sql = format!("UPDATE t SET {name}.part=$2");
        check(&sql, &[name.as_str()], &[]);
    }
}

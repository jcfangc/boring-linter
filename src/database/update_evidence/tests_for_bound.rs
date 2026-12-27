use super::test_support_for_unchecked::check;
const SQL: &str = r#"UPDATE t SET qty=$1 WHERE qty=NULL"#;
const PARAMETERS: &[&str] = &["qty"];
const CALCULATIONS: &[&str] = &[];

#[test]
fn ordinary_null_is_not_a_bound() {
    check(SQL, PARAMETERS, CALCULATIONS);
}

proptest::proptest! {
    #[test]
    fn signed_literal_is_independent(name in "field_[a-z]{1,10}") {
        let sql = format!("UPDATE t SET {name}={name}+1 WHERE {name} >= -2");
        check(&sql, &[], &[]);
    }
}

// The parser emits a custom operator when the minus touches the comparison.
#[test]
fn opaque_operator_does_not_establish_a_bound() {
    const ADJACENT: &str = "UPDATE t SET field_a=field_a+1 WHERE field_a>=-2";
    const EXPECTED: &[&str] = &["field_a"];
    check(ADJACENT, &[], EXPECTED);
}

use super::test_support_for_unchecked::check;
const SQL: &str = r#"UPDATE t SET note=$1,qty=qty+1"#;
const PARAMETERS: &[&str] = &["note"];
const CALCULATIONS: &[&str] = &["qty"];

#[test]
fn independent_diagnostic_groups() {
    check(SQL, PARAMETERS, CALCULATIONS);
}

proptest::proptest! {
    #[test]
    fn revision_does_not_bound_a_calculation(name in "field_[a-z]{1,10}") {
        let sql = format!("UPDATE t SET {name}=$2,qty=qty+1,rev=rev+1 WHERE rev=$1");
        check(&sql, &[], &["qty"]);
    }
}

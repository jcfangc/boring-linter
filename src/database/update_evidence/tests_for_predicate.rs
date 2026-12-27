use super::test_support_for_unchecked::check;
const SQL: &str = r#"UPDATE t SET id=$1,qty=$2 WHERE id=$1"#;
const PARAMETERS: &[&str] = &["qty"];
const CALCULATIONS: &[&str] = &[];

#[test]
fn reused_filter_value_cannot_be_a_revision() {
    check(SQL, PARAMETERS, CALCULATIONS);
}

proptest::proptest! {
    #[test]
    fn changed_revision_protects_parameter(name in "field_[a-z]{1,10}") {
        let sql = format!("UPDATE t SET {name}=$2,rev=rev+1 WHERE rev=$1");
        check(&sql, &[], &[]);
    }
}

use super::test_support_for_unchecked::check;
const SQL: &str = r#"UPDATE t SET qty=$1 WHERE qty=$2 OR active"#;
const PARAMETERS: &[&str] = &["qty"];
const CALCULATIONS: &[&str] = &[];

#[test]
fn or_branch_bypasses_a_guard() {
    check(SQL, PARAMETERS, CALCULATIONS);
}

proptest::proptest! {
    #[test]
    fn both_branches_require_comparison(name in "field_[a-z]{1,10}") {
        let sql = format!("UPDATE t SET {name}={name}+1 WHERE ({name}>0 AND active) OR ({name}=0 AND restored)");
        check(&sql, &[], &[]);
    }
}

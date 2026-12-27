use crate::database::test_support_for_scan::verify;
const FILE: &str = "rules.sql";
const RULE: u16 = 90;
const SQL: &str = "SELECT * FROM a,b FOR UPDATE FOR SHARE";
const EXPECTED: &[usize] = &[1];
#[test]
fn both_issues_report_once() {
    verify(FILE, SQL, RULE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn one_missing_target(name in "rel_[a-z]{1,9}") {
        let sql = format!("SELECT * FROM {name},b WHERE {name}.id=b.id FOR SHARE OF b FOR UPDATE");
        verify(FILE, &sql, RULE, &[1]);
    }
}

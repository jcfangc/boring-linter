use crate::database::test_support_for_scan::verify;
const FILE: &str = "rules.sql";
const RULE: u16 = 90;
const SQL: &str = "SELECT * FROM t WHERE id=$1 OR $2 FOR UPDATE";
const EXPECTED: &[usize] = &[1];
#[test]
fn or_requires_both_branches() {
    verify(FILE, SQL, RULE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn false_branch_cannot_admit_rows(name in "rel_[a-z]{1,9}") {
        let sql = format!("SELECT * FROM {name} WHERE (active AND $1) OR ((FALSE)) FOR SHARE");
        verify(FILE, &sql, RULE, &[]);
    }
}

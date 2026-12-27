use crate::database::test_support_for_scan::verify;
const FILE: &str = "rules.sql";
const RULE: u16 = 90;
const SQL: &str = "SELECT * FROM t WHERE EXISTS (SELECT 1 FROM b WHERE active) FOR UPDATE";
const EXPECTED: &[usize] = &[1];
#[test]
fn unqualified_nested_name_is_ambiguous() {
    verify(FILE, SQL, RULE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn bare_local_column(name in "rel_[a-z]{1,9}") {
        let sql = format!("SELECT * FROM t WHERE {name}=$1 FOR SHARE");
        verify(FILE, &sql, RULE, &[]);
    }
}

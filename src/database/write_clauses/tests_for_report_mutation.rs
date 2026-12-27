use crate::database::test_support_for_scan::verify;
const FILE: &str = "rules.sql";
const RULE: u16 = 85;
const SQL: &str = "UPDATE t SET v=$1 WHERE id=$2 RETURNING id";
const EXPECTED: &[usize] = &[1];
#[test]
fn filtered_write_still_changes_rows() {
    verify(FILE, SQL, RULE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn direct_truncate(name in "rel_[a-z]{1,9}") {
        let sql = format!("TRUNCATE {name}");
        verify(FILE, &sql, RULE, &[1]);
    }
}

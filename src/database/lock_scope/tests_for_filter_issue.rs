use crate::database::test_support_for_scan::verify;
const FILE: &str = "rules.sql";
const RULE: u16 = 90;
const SQL: &str = "SELECT * FROM t LIMIT 1 FOR UPDATE";
const EXPECTED: &[usize] = &[1];
#[test]
fn limit_cannot_replace_where() {
    verify(FILE, SQL, RULE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn true_is_unconditional(name in "rel_[a-z]{1,9}") {
        let sql = format!("SELECT * FROM {name} WHERE ((TRUE)) FOR SHARE");
        verify(FILE, &sql, RULE, &[1]);
    }
}

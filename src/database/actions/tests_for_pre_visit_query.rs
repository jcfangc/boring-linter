use crate::database::test_support_for_scan::verify;
const FILE: &str = "rules.sql";
const RULE: u16 = 90;
const SQL: &str = "EXPLAIN SELECT * FROM t FOR UPDATE";
const EXPECTED: &[usize] = &[];
#[test]
fn inactive_plan_skips_lock() {
    verify(FILE, SQL, RULE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn nested_lock_owns_filter(name in "rel_[a-z]{1,9}") {
        let sql = format!("WITH locked AS (\nSELECT * FROM {name} FOR SHARE) SELECT * FROM locked WHERE active");
        verify(FILE, &sql, RULE, &[2]);
    }
}

use crate::database::test_support_for_scan::verify;
const FILE: &str = "rules.sql";
const RULE: u16 = 86;
const SQL: &str = "EXPLAIN SELECT x INTO b FROM a";
const EXPECTED: &[usize] = &[];
#[test]
fn inactive_plan_skips_into() {
    verify(FILE, SQL, RULE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn executing_plan_reports_into(name in "rel_[a-z]{1,9}") {
        let sql = format!("EXPLAIN ANALYZE\nSELECT x INTO {name} FROM a");
        verify(FILE, &sql, RULE, &[2]);
    }
}

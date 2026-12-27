use crate::database::test_support_for_scan::verify;
const FILE: &str = "rules.sql";
const RULE: u16 = 83;
const SQL: &str = "EXPLAIN DELETE FROM t";
const EXPECTED: &[usize] = &[];
#[test]
fn plan_only() {
    verify(FILE, SQL, RULE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn analyze_executes(name in "rel_[a-z]{1,9}") {
        let sql = format!("EXPLAIN (ANALYZE TRUE)\nDELETE FROM {name}");
        verify(FILE, &sql, RULE, &[2]);
    }
}

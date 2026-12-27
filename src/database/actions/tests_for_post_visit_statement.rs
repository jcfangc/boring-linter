use crate::database::test_support_for_scan::verify;
const FILE: &str = "rules.sql";
const RULE: u16 = 85;
const SQL: &str = "EXPLAIN DELETE FROM t;\nUPDATE t SET x=2";
const EXPECTED: &[usize] = &[2];
#[test]
fn resume_after_explain() {
    verify(FILE, SQL, RULE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn resume_at_executed_sibling(name in "rel_[a-z]{1,9}") {
        let sql = format!("CREATE RULE act AS ON INSERT TO {name} DO ALSO (EXPLAIN DELETE FROM a;\nUPDATE b SET x=1);");
        verify(FILE, &sql, RULE, &[2]);
    }
}

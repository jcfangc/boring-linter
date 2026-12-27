use crate::database::test_support_for_scan::verify;
const FILE: &str = "runtime.sql";
const RULE_NUMBER: u16 = 77;
const SQL: &str = "BEGIN; UPDATE accounts SET active=true; TRUNCATE accounts; COMMIT;";
const EXPECTED: &[usize] = &[];

#[test]
fn control_and_data_statements_leave_schema_unchanged() {
    verify(FILE, SQL, RULE_NUMBER, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn executed_plan_inherits_schema_effect(name in "item_[a-z]{1,10}") {
        let sql = format!("EXPLAIN ANALYZE SELECT 1 INTO {name}");
        verify(FILE, &sql, RULE_NUMBER, &[1]);
    }
}

use crate::database::test_support_for_scan::verify;
const FILE: &str = "runtime.sql";
const RULE_NUMBER: u16 = 77;
const SQL: &str = "EXPLAIN (ANALYZE FALSE) SELECT 1 INTO snapshot";
const EXPECTED: &[usize] = &[];

#[test]
fn plain_explain_does_not_execute_into() {
    verify(FILE, SQL, RULE_NUMBER, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn ordinary_projection_is_not_a_destination(name in "item_[a-z]{1,10}") {
        let sql = format!("SELECT 'INTO {name}' FROM {name}");
        verify(FILE, &sql, RULE_NUMBER, &[]);
    }
}

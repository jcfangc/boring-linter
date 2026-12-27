use crate::database::test_support_for_scan::verify;
const FILE: &str = "runtime.sql";
const RULE_NUMBER: u16 = 59;
const SQL: &str = "CREATE TABLE t (id bigint GENERATED ALWAYS AS IDENTITY,\n v bigint GENERATED ALWAYS AS (id+1) STORED);";
const EXPECTED: &[usize] = &[2];

#[test]
fn generated_and_identity_are_distinct() {
    verify(FILE, SQL, RULE_NUMBER, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn stored_column_name_is_not_inferred(name in "item_[a-z]{1,10}") {
        let sql = format!("CREATE TABLE t (id bigint, {name} bigint GENERATED ALWAYS AS (id+1) STORED);");
        verify(FILE, &sql, RULE_NUMBER, &[1]);
    }
}

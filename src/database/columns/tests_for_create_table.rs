use crate::database::test_support_for_scan::verify;
const FILE: &str = "runtime.sql";
const RULE_NUMBER: u16 = 55;
const SQL: &str = "CREATE TABLE t (id int UNIQUE NOT NULL);";
const EXPECTED: &[usize] = &[1];

#[test]
fn unique_is_not_primary() {
    verify(FILE, SQL, RULE_NUMBER, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn inline_key_establishes_identity(name in "item_[a-z]{1,10}") {
        let sql = format!("CREATE TABLE {name} (id bigint PRIMARY KEY);");
        verify(FILE, &sql, RULE_NUMBER, &[]);
    }
}

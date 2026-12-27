use crate::database::test_support_for_scan::verify;
const FILE: &str = "runtime.sql";
const RULE_NUMBER: u16 = 54;
const SQL: &str = "CREATE TABLE t (id serial,\n value custom.serial);";
const EXPECTED: &[usize] = &[2];

#[test]
fn only_unqualified_serial_is_intrinsically_required() {
    verify(FILE, SQL, RULE_NUMBER, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn explicit_not_null_establishes_requirement(name in "item_[a-z]{1,10}") {
        let sql = format!("CREATE TABLE t ({name} text NOT NULL);");
        verify(FILE, &sql, RULE_NUMBER, &[]);
    }
}

use super::test_support_for_scan::verify;
const FILE: &str = "run.sql";
const RULE: u16 = 58;
const SQL: &str = "SELECT * FROM INVENTORY;\nDELETE FROM inventory";
const EXPECTED: &[usize] = &[2];

#[test]
fn unquoted_names_fold() {
    verify(FILE, SQL, RULE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn quoted_case_is_significant(name in "rel_[a-z]{1,9}") {
        let sql = format!("SELECT * FROM \"X{name}\"; DELETE FROM x{name}");
        verify(FILE, &sql, RULE, &[]);
    }
}

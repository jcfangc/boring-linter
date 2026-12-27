use crate::database::test_support_for_scan::verify;
const FILE: &str = "run.sql";
const RULE: u16 = 58;
const SQL: &str = "SELECT * FROM \"a\"\"sample_item\";\nDELETE FROM \"a\"\"sample_item\"";
const EXPECTED: &[usize] = &[2];
#[test]
fn embedded_quote() {
    verify(FILE, SQL, RULE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn quoted_dot_is_data(name in "rel_[a-z]{1,9}") {
        let sql = format!("SELECT * FROM \"a.{name}\"; DELETE FROM a.{name}");
        verify(FILE, &sql, RULE, &[]);
    }
}

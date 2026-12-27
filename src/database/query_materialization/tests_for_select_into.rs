use crate::database::test_support_for_scan::verify;
const FILE: &str = "rules.sql";
const RULE: u16 = 86;
const SQL: &str = "SELECT id\nINTO recent FROM t";
const EXPECTED: &[usize] = &[1];
#[test]
fn anchor_on_select() {
    verify(FILE, SQL, RULE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn plain_projection(name in "rel_[a-z]{1,9}") {
        let sql = format!("SELECT id AS {name} FROM t");
        verify(FILE, &sql, RULE, &[]);
    }
}

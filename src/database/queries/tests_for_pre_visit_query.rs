use crate::database::test_support_for_scan::verify;
const FILE: &str = "run.sql";
const RULE: u16 = 58;
const SQL: &str = "SELECT * FROM sample_item FOR UPDATE";
const EXPECTED: &[usize] = &[1];
#[test]
fn standalone_lock() {
    verify(FILE, SQL, RULE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn lock_and_write(name in "rel_[a-z]{1,9}") {
        let sql = format!("SELECT * FROM {name} FOR SHARE;\nDELETE FROM {name}");
        verify(FILE, &sql, RULE, &[1, 2]);
    }
}

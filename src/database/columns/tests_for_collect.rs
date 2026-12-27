use crate::database::test_support_for_scan::verify;
const FILE: &str = "runtime.sql";
const RULE_NUMBER: u16 = 54;
const SQL: &str = "CREATE TABLE t (a int, b int,\n c int, PRIMARY KEY(a,b));";
const EXPECTED: &[usize] = &[2];

#[test]
fn composite_key_covers_all_local_members() {
    verify(FILE, SQL, RULE_NUMBER, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn foreign_key_does_not_imply_non_null(name in "item_[a-z]{1,10}") {
        let sql = format!("CREATE TABLE t ({name} int REFERENCES parent(id));");
        verify(FILE, &sql, RULE_NUMBER, &[1]);
    }
}

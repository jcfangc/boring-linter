use crate::database::test_support_for_scan::verify;
const FILE: &str = "rules.sql";
const RULE: u16 = 86;
const SQL: &str = "CREATE TABLE t AS SELECT 1 WITH NO DATA";
const EXPECTED: &[usize] = &[];
#[test]
fn structure_only() {
    verify(FILE, SQL, RULE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn explicit_data(name in "rel_[a-z]{1,9}") {
        let sql = format!("CREATE TABLE {name} AS SELECT 1 WITH DATA");
        verify(FILE, &sql, RULE, &[1]);
    }
}

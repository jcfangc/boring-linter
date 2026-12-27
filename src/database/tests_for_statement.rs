use super::test_support_for_scan::verify;
const FILE: &str = "run.sql";
const RULE: u16 = 58;
const SQL: &str = "BEGIN; COMMIT;\nSTART TRANSACTION; ROLLBACK";
const EXPECTED: &[usize] = &[1, 2];

#[test]
fn commit_is_not_opener() {
    verify(FILE, SQL, RULE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn ddl_breaks_adjacency(name in "rel_[a-z]{1,9}") {
        let sql = format!("TABLE {name}; CREATE TABLE other(id int); DELETE FROM {name}");
        verify(FILE, &sql, RULE, &[]);
    }
}
